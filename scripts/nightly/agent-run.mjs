// The nightly run's real-agent check (docs/testing/nightly.md): Claude Code,
// headless, with af-mcp alone, reviews one node of one sample case on a
// scratch copy, and the outcome is checked by a scripted MCP client of its
// own, not by what the agent says it did.
//
//   node scripts/nightly/agent-run.mjs --af-mcp <af-mcp.exe> --out <folder>
//     [--case testdata/sacm/prechecks.sacm.xmi] [--node G3] [--model sonnet]
//     [--budget-usd 2] [--max-turns 40] [--timeout-minutes 15]
//     [--tolerate AF-MCP-006] [--claude claude]
//
// It starts nothing that outlives it: af-mcp is the agent's child, given a
// folder of the run's own as the only one allowed, and an empty folder to
// look for the desktop application in, so an application the user has open
// is never found. The session is not kept (--no-session-persistence).
//
// Passed when: claude exits 0 within the time and its turns; the review
// report beside the scratch case exists and reads; each pass of the node's
// packet has a finding or a nothing-found mark; the case file is unchanged;
// and no refusal came back but those tolerated (AF-MCP-006 by default) and
// the review's own (AF-REVIEW-*), which tell the agent what to correct: those
// are listed, not failed.
//
// Writes into --out: transcript.jsonl (stream-json), claude-stderr.log,
// mcp.json, prompt.txt, the scratch case and its report under case/, and
// result.json. Exits 0 when passed, 1 when not, 2 when it could not run.

import { spawn, spawnSync } from 'node:child_process';
import { copyFileSync, createWriteStream, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename, delimiter, dirname, extname, isAbsolute, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { finished } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';

const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const args = process.argv.slice(2);
const option = (name, fallback) => {
  const at = args.indexOf(name);
  return at >= 0 && at + 1 < args.length ? args[at + 1] : fallback;
};

const afMcp = option('--af-mcp');
const outArg = option('--out');
if (!afMcp || !outArg) {
  console.error('usage: node scripts/nightly/agent-run.mjs --af-mcp <af-mcp.exe> --out <folder> [options]');
  process.exit(2);
}
const out = resolve(outArg);
const source = resolve(repo, option('--case', 'testdata/sacm/prechecks.sacm.xmi'));
const node = option('--node', 'G3');
const model = option('--model', 'sonnet');
const budgetUsd = option('--budget-usd', '2');
const maxTurns = Number(option('--max-turns', '40'));
const timeoutMinutes = Number(option('--timeout-minutes', '15'));
const tolerated = option('--tolerate', 'AF-MCP-006').split(',').filter(Boolean);
const claudeCommand = option('--claude', 'claude');

if (!existsSync(afMcp)) {
  console.error(`af-mcp not found: ${afMcp}`);
  process.exit(2);
}
if (!existsSync(source)) {
  console.error(`sample case not found: ${source}`);
  process.exit(2);
}

rmSync(out, { recursive: true, force: true });
const caseDir = join(out, 'case');
const instances = join(out, 'instances');
const work = join(out, 'work');
for (const folder of [caseDir, instances, work]) mkdirSync(folder, { recursive: true });
const caseName = basename(source);
const scratchCase = join(caseDir, caseName);
copyFileSync(source, scratchCase);
const original = readFileSync(scratchCase);

// ===== The agent =====

const config = join(out, 'mcp.json');
writeFileSync(
  config,
  `${JSON.stringify(
    {
      mcpServers: {
        'assurance-forge': { command: resolve(afMcp), args: ['--allow', caseDir], env: { ASSURANCE_FORGE_INSTANCES: instances } },
      },
    },
    null,
    2,
  )}\n`,
);

const prompt = `Use only the assurance-forge MCP tools. One safety case file is in the folder this server was allowed.
1. Call cases, then open_case with the case it lists.
2. Review node ${node} against the Safety Case Core Guidelines: call review_packet for ${node} and work through each of its passes. For each pass, either call file_finding for each problem you find in that pass, or, if you find none, call mark_nothing_found for that pass. Every pass must end with at least one finding or a nothing-found mark.
3. Call save_review.
4. End with a short summary: what you filed in each pass, and each refusal you met.`;
writeFileSync(join(out, 'prompt.txt'), `${prompt}\n`);

const claudeArgs = [
  '-p',
  prompt,
  '--model',
  model,
  '--mcp-config',
  config,
  '--strict-mcp-config',
  '--allowedTools',
  'mcp__assurance-forge',
  // No built-in tool: the agent reaches the case through af-mcp alone.
  '--tools',
  '',
  '--disable-slash-commands',
  // The user's own settings and hooks stay out of the run.
  '--setting-sources',
  'project',
  '--no-session-persistence',
  '--max-budget-usd',
  budgetUsd,
  '--output-format',
  'stream-json',
  '--verbose',
];

// Found as Windows finds it: claude.exe from the native installer, or an
// npm shim (claude.cmd), which only a shell runs.
function resolveCommand(name) {
  if (process.platform !== 'win32' || isAbsolute(name)) return name;
  const extensions = ['.exe', '.cmd', '.bat', '.com'];
  for (const folder of (process.env.PATH ?? '').split(delimiter).filter(Boolean)) {
    for (const extension of extname(name) ? [''] : extensions) {
      const candidate = join(folder, `${name}${extension}`);
      if (existsSync(candidate)) return candidate;
    }
  }
  return name;
}
const claudePath = resolveCommand(claudeCommand);

// One argument as Windows programs read their command line: a backslash
// doubled before a quote and at the end, a quote escaped, all in quotes.
function quoteForWindows(argument) {
  const escaped = argument.replace(/(\\*)"/g, '$1$1\\"').replace(/(\\+)$/, '$1$1');
  return `"${escaped}"`;
}
const throughShell = process.platform === 'win32' && /\.(cmd|bat)$/i.test(claudePath);

const started = Date.now();
const transcriptPath = join(out, 'transcript.jsonl');
const transcript = createWriteStream(transcriptPath);
const stderrLog = createWriteStream(join(out, 'claude-stderr.log'));
let timedOut = false;
let spawnError = null;
const exitCode = await new Promise((resolveExit) => {
  let settled = false;
  const done = (code) => {
    if (!settled) {
      settled = true;
      resolveExit(code);
    }
  };
  let child;
  try {
    // A shim runs in cmd.exe, which ends an argument at a line break: the
    // prompt goes on stdin there (claude -p reads it from there), and the
    // other arguments are quoted as cmd.exe needs.
    const spawnArgs = throughShell
      ? claudeArgs.filter((argument) => argument !== prompt).map(quoteForWindows)
      : claudeArgs;
    // Through the shell, one command line already quoted (Node no longer
    // takes arguments with shell: true).
    const [command, commandArgs] = throughShell ? [[`"${claudePath}"`, ...spawnArgs].join(' '), []] : [claudePath, spawnArgs];
    child = spawn(command, commandArgs, {
      cwd: work,
      env: process.env,
      stdio: [throughShell ? 'pipe' : 'ignore', 'pipe', 'pipe'],
      windowsHide: true,
      shell: throughShell,
    });
    if (throughShell) child.stdin.end(prompt);
  } catch (error) {
    spawnError = String(error);
    done(null);
    return;
  }
  child.on('error', (error) => {
    spawnError = String(error);
    done(null);
  });
  child.stdout.pipe(transcript);
  child.stderr.pipe(stderrLog);
  const timer = setTimeout(
    () => {
      timedOut = true;
      if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
      else child.kill('SIGKILL');
    },
    timeoutMinutes * 60 * 1000,
  );
  // 'close', not 'exit': it comes once claude's output has all been read.
  child.on('close', (code) => {
    clearTimeout(timer);
    done(code);
  });
});
for (const stream of [transcript, stderrLog]) {
  if (!stream.writableEnded) stream.end();
  await finished(stream).catch(() => undefined);
}
const seconds = Math.round((Date.now() - started) / 1000);

// ===== What the transcript says =====

const events = [];
if (existsSync(transcriptPath)) {
  for (const line of readFileSync(transcriptPath, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    try {
      events.push(JSON.parse(line));
    } catch {
      // A line cut short by a kill; the rest is still read.
    }
  }
}
const final = events.findLast((event) => event.type === 'result') ?? null;
const toolsCalled = {};
const refusals = [];
const textOf = (content) =>
  typeof content === 'string' ? content : Array.isArray(content) ? content.map((part) => (typeof part === 'string' ? part : (part?.text ?? ''))).join('') : '';
for (const event of events) {
  const content = event.message?.content;
  if (!Array.isArray(content)) continue;
  for (const part of content) {
    if (part?.type === 'tool_use') toolsCalled[part.name] = (toolsCalled[part.name] ?? 0) + 1;
    if (part?.type === 'tool_result' && part.is_error) {
      const text = textOf(part.content);
      let code = null;
      try {
        code = JSON.parse(text)?.code ?? null;
      } catch {
        code = /"code"\s*:\s*"([A-Z]+(?:-[A-Z]+)*-\d{3})"/.exec(text)?.[1] ?? null;
      }
      refusals.push({ code, text: code ? undefined : text.slice(0, 300) });
    }
  }
}

// ===== What af-mcp says, asked by a client of our own =====

function mcpClient() {
  const child = spawn(resolve(afMcp), ['--allow', caseDir], {
    env: { ...process.env, ASSURANCE_FORGE_INSTANCES: instances },
    stdio: ['pipe', 'pipe', 'ignore'],
    windowsHide: true,
  });
  const waiting = new Map();
  let next = 0;
  createInterface({ input: child.stdout }).on('line', (line) => {
    let message;
    try {
      message = JSON.parse(line);
    } catch {
      return;
    }
    const resolver = waiting.get(message.id);
    if (resolver) {
      waiting.delete(message.id);
      resolver(message);
    }
  });
  const write = (message) => child.stdin.write(`${JSON.stringify(message)}\n`);
  const send = (method, params) =>
    new Promise((done, fail) => {
      next += 1;
      const id = next;
      const timer = setTimeout(() => fail(new Error(`${method}: no answer in 60 s`)), 60_000);
      waiting.set(id, (message) => {
        clearTimeout(timer);
        done(message);
      });
      write({ jsonrpc: '2.0', id, method, params });
    });
  const tool = async (name, toolArgs) => {
    const answer = await send('tools/call', { name, arguments: toolArgs });
    const result = answer.result ?? {};
    const value = JSON.parse(result.content?.[0]?.text ?? 'null');
    if (result.isError) throw new Error(`${name} refused: ${value?.code ?? JSON.stringify(answer.error ?? value)}`);
    return value;
  };
  return {
    async start() {
      const answer = await send('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'nightly-check', version: '1.0.0' } });
      if (!answer.result) throw new Error(`initialize: ${JSON.stringify(answer.error)}`);
      write({ jsonrpc: '2.0', method: 'notifications/initialized' });
    },
    tool,
    stop: () => child.kill(),
  };
}

const failures = [];
let passes = [];
let report = null;
let reportName = null;
const client = mcpClient();
try {
  await client.start();
  const opened = await client.tool('open_case', { path: caseName });
  reportName = opened.review ?? null;
  const packet = await client.tool('review_packet', { node });
  passes = (packet.packet?.passes ?? []).map((pass) => pass.id ?? null);
} catch (error) {
  failures.push(`the check's own client: ${error.message}`);
} finally {
  client.stop();
}

if (!reportName) failures.push('no review report beside the scratch case (save_review not called, or it failed)');
else {
  try {
    report = JSON.parse(readFileSync(join(caseDir, reportName), 'utf8'));
    if (report.format !== 'assurance-forge-review') failures.push(`the review report's format is ${JSON.stringify(report.format)}`);
  } catch (error) {
    failures.push(`the review report does not read: ${error.message}`);
  }
}

const findings = (report?.findings ?? []).filter((finding) => finding.node === node);
const marks = (report?.marks ?? []).filter((mark) => mark.node === node);
const perPass = passes.map((pass) => ({
  pass,
  findings: findings.filter((finding) => (finding.pass ?? null) === pass).length,
  marked: marks.some((mark) => (mark.pass ?? null) === pass),
}));
if (report && passes.length === 0) failures.push(`the packet of ${node} has no passes`);
for (const entry of perPass) {
  if (report && entry.findings === 0 && !entry.marked) failures.push(`pass ${entry.pass ?? '(the one pass)'} has neither a finding nor a nothing-found mark`);
}

if (!readFileSync(scratchCase).equals(original)) failures.push('the case file was changed');

if (spawnError) failures.push(`claude did not start: ${spawnError}`);
if (timedOut) failures.push(`claude was stopped after ${timeoutMinutes} minutes`);
else if (exitCode !== 0 && !spawnError) failures.push(`claude exited ${exitCode}`);
if (!final) failures.push('the transcript has no result');
else {
  if (final.is_error) failures.push(`claude's result is an error (${final.subtype})`);
  if (typeof final.num_turns === 'number' && final.num_turns > maxTurns) failures.push(`${final.num_turns} turns, over the budget of ${maxTurns}`);
}

// Every refusal fails but the review's own, which tell the agent what to
// correct, and those tolerated.
const unexpected = refusals.filter((refusal) => !refusal.code || (!refusal.code.startsWith('AF-REVIEW-') && !tolerated.includes(refusal.code)));
for (const refusal of unexpected) failures.push(refusal.code ? `refused ${refusal.code}` : 'a tool call failed with no code (a permission denied, or an error of MCP itself)');

const result = {
  passed: failures.length === 0,
  failures,
  case: caseName,
  node,
  model,
  exitCode,
  timedOut,
  seconds,
  turns: final?.num_turns ?? null,
  costUsd: final?.total_cost_usd ?? null,
  maxTurns,
  budgetUsd: Number(budgetUsd),
  toolsCalled,
  refusals,
  passes: perPass,
  report: reportName,
};
writeFileSync(join(out, 'result.json'), `${JSON.stringify(result, null, 2)}\n`);

const counts = refusals.reduce((all, refusal) => ({ ...all, [refusal.code ?? 'no code']: (all[refusal.code ?? 'no code'] ?? 0) + 1 }), {});
console.log(`claude: exit ${exitCode}${timedOut ? ' (timed out)' : ''}, ${seconds} s, ${result.turns ?? '?'} turns, cost ${result.costUsd ?? '?'} USD`);
console.log(`tools called: ${Object.entries(toolsCalled).map(([name, count]) => `${name.replace('mcp__assurance-forge__', '')} ${count}`).join(', ') || 'none'}`);
console.log(`refusals: ${Object.entries(counts).map(([code, count]) => `${code} ${count}`).join(', ') || 'none'}`);
for (const entry of perPass) console.log(`pass ${entry.pass ?? '(one)'}: ${entry.findings} finding(s)${entry.marked ? ', marked nothing found' : ''}`);
console.log(result.passed ? 'agent run passed' : `agent run FAILED:\n${failures.map((line) => `- ${line}`).join('\n')}`);
process.exit(result.passed ? 0 : 1);
