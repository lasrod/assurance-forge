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
// packet has a finding or a nothing-found mark, or the agent's answer names
// a guideline of the pass with cannot_judge (SCCG 0.12: Assurance Forge
// does not yet record that assessment, #1397); the case file is unchanged;
// and no refusal came back but those tolerated (AF-MCP-006 by default) and
// the review's own (AF-REVIEW-*), which tell the agent what to correct: those
// are listed, not failed.
//
// Writes into --out: transcript.jsonl (stream-json), claude-stderr.log,
// mcp.json, prompt.txt, the scratch case and its report under case/, and
// result.json. Exits 0 when passed, 1 when not, 2 when it could not run.

import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { reportAssessments } from '../lib/assessments.mjs';
import { billingFailure, planOnlyEnv, mcpClient as scriptedClient, readTranscript, runClaude, summarizeTranscript } from '../lib/claude-session.mjs';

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
2. Review node ${node} against the Safety Case Core Guidelines: call review_packet for ${node} and work through each of its passes. For each pass, either call file_finding for each problem you find in that pass, or, if you find none, call mark_nothing_found for that pass. Every pass must end with at least one finding or a nothing-found mark, unless a guideline of it cannot be judged on the data supplied: then leave that pass unmarked and, in your summary, give each such guideline on a line of its own as its id followed by cannot_judge and the package that stopped it with its state (for example "CL.5: cannot_judge, DIRECT_CONTEXT partial").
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

const transcriptPath = join(out, 'transcript.jsonl');
const { exitCode, timedOut, spawnError, seconds: elapsed } = await runClaude({
  claudeCommand,
  args: claudeArgs,
  prompt,
  cwd: work,
  env: process.env,
  transcriptPath,
  stderrPath: join(out, 'claude-stderr.log'),
  timeoutMinutes,
});
const seconds = Math.round(elapsed);

// ===== What the transcript says =====

const summary = summarizeTranscript(readTranscript(transcriptPath));
const { final, toolsCalled, refusals } = summary;

// ===== What af-mcp says, asked by a client of our own =====

const mcpClient = () =>
  scriptedClient({
    command: afMcp,
    args: ['--allow', caseDir],
    env: { ...process.env, ASSURANCE_FORGE_INSTANCES: instances },
    clientName: 'nightly-check',
  });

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
  passes = (packet.packet?.passes ?? []).map((pass) => ({ id: pass.id ?? null, guidelines: pass.guideline_ids ?? [] }));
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

// Each guideline of each pass assessed once (D3 of the SCCG 0.12 plan;
// #1397, L6c): by a finding, the agent's assess (cannot_judge with the
// package that stopped it among them), or the pass's nothing-found mark. A
// pass with a guideline left unassessed is not done.
const perPass = passes.map(({ id: pass, guidelines }) => {
  const stands = reportAssessments(report, { node, pass, guidelines });
  return { pass, guidelines, findings: stands.findings, marked: stands.marked, left: stands.left, cannotJudge: stands.cannotJudge };
});
if (report && passes.length === 0) failures.push(`the packet of ${node} has no passes`);
for (const entry of report ? perPass : []) {
  if (entry.left.length > 0) failures.push(`pass ${entry.pass ?? '(the one pass)'} leaves ${entry.left.join(', ')} unassessed: no finding, assessment or nothing-found mark`);
}

if (!readFileSync(scratchCase).equals(original)) failures.push('the case file was changed');

if (spawnError) failures.push(`claude did not start: ${spawnError}`);
// The Claude plan only: a session that bills an API account fails.
const billing = billingFailure(summary);
if (billing) failures.push(billing);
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
  billingSource: summary.billingSource,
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
  // Left out of the session's environment, so it runs on the Claude plan
  // (names only).
  environmentRemoved: planOnlyEnv(process.env).removed,
};
writeFileSync(join(out, 'result.json'), `${JSON.stringify(result, null, 2)}\n`);

const counts = refusals.reduce((all, refusal) => ({ ...all, [refusal.code ?? 'no code']: (all[refusal.code ?? 'no code'] ?? 0) + 1 }), {});
console.log(`claude: exit ${exitCode}${timedOut ? ' (timed out)' : ''}, ${seconds} s, ${result.turns ?? '?'} turns, cost ${result.costUsd ?? '?'} USD`);
console.log(`tools called: ${Object.entries(toolsCalled).map(([name, count]) => `${name.replace('mcp__assurance-forge__', '')} ${count}`).join(', ') || 'none'}`);
console.log(`refusals: ${Object.entries(counts).map(([code, count]) => `${code} ${count}`).join(', ') || 'none'}`);
for (const entry of perPass) {
  const stopped = entry.cannotJudge.map((each) => `${each.guideline} cannot_judge (${each.package} ${each.state})`).join(', ');
  console.log(`pass ${entry.pass ?? '(one)'}: ${entry.findings} finding(s)${entry.marked ? ', marked nothing found' : ''}${stopped ? `, ${stopped}` : ''}`);
}
console.log(result.passed ? 'agent run passed' : `agent run FAILED:\n${failures.map((line) => `- ${line}`).join('\n')}`);
process.exit(result.passed ? 0 : 1);
