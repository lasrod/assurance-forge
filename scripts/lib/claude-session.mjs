// What the nightly's real-agent check (scripts/nightly/agent-run.mjs) and the
// review-quality eval (scripts/eval/review-eval.mjs) share: starting Claude
// Code headless with Windows quoting, reading its stream-json transcript for
// the model, turns, cost and refusals, and a scripted MCP client of our own
// that asks af-mcp directly, with no model.

import { spawn, spawnSync } from 'node:child_process';
import { createWriteStream, existsSync, readFileSync } from 'node:fs';
import { delimiter, extname, isAbsolute, join, resolve } from 'node:path';
import { createInterface } from 'node:readline';
import { finished } from 'node:stream/promises';

// Found as Windows finds it: claude.exe from the native installer, or an
// npm shim (claude.cmd), which only a shell runs.
export function resolveCommand(name) {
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

// One argument as Windows programs read their command line: a backslash
// doubled before a quote and at the end, a quote escaped, all in quotes.
export function quoteForWindows(argument) {
  const escaped = argument.replace(/(\\*)"/g, '$1$1\\"').replace(/(\\+)$/, '$1$1');
  return `"${escaped}"`;
}

// The variables that would send a session to the API, billed per token,
// instead of the user's Claude plan: an API key or token, any other
// ANTHROPIC_* setting (a base URL, a custom header), and a cloud provider.
// The nightly and the eval run on the plan alone (RA1; the maintainer's
// decision of 18 December 2026), so these never reach claude, af-mcp or a
// scripted client, and no option lets them through.
const PROVIDER_SWITCHES = ['CLAUDE_CODE_USE_BEDROCK', 'CLAUDE_CODE_USE_VERTEX', 'CLAUDE_CODE_USE_FOUNDRY'];
export const isApiBillingVariable = (name) => /^ANTHROPIC_/i.test(name) || PROVIDER_SWITCHES.includes(name.toUpperCase());

// `env` without those variables, and the names of those removed (never
// their values).
export function planOnlyEnv(env = process.env) {
  const kept = {};
  const removed = [];
  for (const [name, value] of Object.entries(env)) {
    if (isApiBillingVariable(name)) removed.push(name);
    else kept[name] = value;
  }
  return { env: kept, removed: removed.sort() };
}

const runsThroughShell = (path) => process.platform === 'win32' && /\.(cmd|bat)$/i.test(path);

// `claude --version`, as the session will run it: "2.1.322 (Claude Code)".
export function claudeVersion(claudeCommand = 'claude', env = process.env) {
  const path = resolveCommand(claudeCommand);
  const shell = runsThroughShell(path);
  const answer = spawnSync(shell ? `"${path}" --version` : path, shell ? [] : ['--version'], {
    encoding: 'utf8',
    env: planOnlyEnv(env).env,
    shell,
    windowsHide: true,
  });
  if (answer.status !== 0) return null;
  return answer.stdout.trim() || null;
}

// Runs `claude` with `args` once, the prompt given in `args` or, through a
// shim, on stdin. Its stream-json goes to `transcriptPath` and its stderr to
// `stderrPath`. Killed with its children after `timeoutMinutes`. `onSpawn`
// is given the child as it starts, and `onClose` once it has ended, so a
// caller can kill every session still running before it exits. The
// session never sees a variable that would bill the API (planOnlyEnv).
// Resolves to { exitCode, timedOut, spawnError, seconds }.
// The account a session bills, as its init event's apiKeySource says it:
// `none` is the Claude plan (a subscription login). Anything else (a
// Console or API key login, an ANTHROPIC_API_KEY from wherever) bills per
// token, which the eval and the nightly never do (RA1).
export const PLAN_BILLING_SOURCE = 'none';

// The sources Claude Code names, kept and shown as these labels only: a
// value it does not name is `another source`, so nothing it says there is
// ever written out or logged as it came.
const BILLING_SOURCES = [PLAN_BILLING_SOURCE, 'ANTHROPIC_API_KEY', 'ANTHROPIC_AUTH_TOKEN', 'apiKeyHelper', '/login managed key'];
export function billingSourceLabel(source) {
  if (source === null || source === undefined) return null;
  // By index, so what is kept is always one of our own strings.
  const at = BILLING_SOURCES.indexOf(source);
  return at >= 0 ? BILLING_SOURCES[at] : 'another source';
}

// Why a session's billing is not the plan, or null when it is or when the
// session never reached its init event (then it made no model call).
export function billingFailure(summary) {
  if (summary.model === null && summary.claudeCodeVersion === null) return null;
  if (summary.billingSource === PLAN_BILLING_SOURCE) return null;
  return `a session reported apiKeySource ${JSON.stringify(summary.billingSource)}, not ${JSON.stringify(PLAN_BILLING_SOURCE)}: it bills an API account, not the Claude plan`;
}

// `onInit(init, child)` is called with the session's init event as soon as
// it is read, before the model's first turn, so a caller can stop a
// session that bills the wrong account at once.
export async function runClaude({ claudeCommand = 'claude', args, prompt, cwd, env = process.env, transcriptPath, stderrPath, timeoutMinutes, onSpawn, onClose, onInit }) {
  const claudePath = resolveCommand(claudeCommand);
  const throughShell = runsThroughShell(claudePath);
  const started = Date.now();
  const transcript = createWriteStream(transcriptPath);
  const stderrLog = createWriteStream(stderrPath);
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
      const spawnArgs = throughShell ? args.filter((argument) => argument !== prompt).map(quoteForWindows) : args;
      // Through the shell, one command line already quoted (Node no longer
      // takes arguments with shell: true).
      const [command, commandArgs] = throughShell ? [[`"${claudePath}"`, ...spawnArgs].join(' '), []] : [claudePath, spawnArgs];
      child = spawn(command, commandArgs, {
        cwd,
        env: planOnlyEnv(env).env,
        stdio: [throughShell ? 'pipe' : 'ignore', 'pipe', 'pipe'],
        windowsHide: true,
        shell: throughShell,
      });
      if (throughShell) child.stdin.end(prompt);
      onSpawn?.(child);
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
    if (onInit) {
      let pending = '';
      const watch = (chunk) => {
        pending += chunk.toString('utf8');
        let at;
        while ((at = pending.indexOf('\n')) >= 0) {
          const line = pending.slice(0, at);
          pending = pending.slice(at + 1);
          let event;
          try {
            event = JSON.parse(line);
          } catch {
            continue;
          }
          if (event?.type === 'system' && event.subtype === 'init') {
            child.stdout.off('data', watch);
            onInit(event, child);
            return;
          }
        }
      };
      child.stdout.on('data', watch);
    }
    child.stderr.pipe(stderrLog);
    const timer = setTimeout(
      () => {
        timedOut = true;
        killTree(child);
      },
      timeoutMinutes * 60 * 1000,
    );
    // 'close', not 'exit': it comes once claude's output has all been read.
    child.on('close', (code) => {
      clearTimeout(timer);
      onClose?.(child);
      done(code);
    });
  });
  for (const stream of [transcript, stderrLog]) {
    if (!stream.writableEnded) stream.end();
    await finished(stream).catch(() => undefined);
  }
  return { exitCode, timedOut, spawnError, seconds: (Date.now() - started) / 1000 };
}

// Kills a process and its children: on Windows a shim's cmd.exe, claude
// and the af-mcp it started all go.
export function killTree(child) {
  if (!child?.pid || child.exitCode !== null) return;
  if (process.platform === 'win32') spawnSync('taskkill', ['/PID', String(child.pid), '/T', '/F'], { stdio: 'ignore' });
  else child.kill('SIGKILL');
}

// The transcript's events, one per line; a line cut short by a kill is left
// out and the rest still read.
export function readTranscript(path) {
  const events = [];
  if (!existsSync(path)) return events;
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    if (!line.trim()) continue;
    try {
      events.push(JSON.parse(line));
    } catch {
      // cut short
    }
  }
  return events;
}

const textOf = (content) =>
  typeof content === 'string' ? content : Array.isArray(content) ? content.map((part) => (typeof part === 'string' ? part : (part?.text ?? ''))).join('') : '';

// A refused tool call's code: af-mcp answers a refusal as JSON with `code`.
export function refusalCode(text) {
  try {
    return JSON.parse(text)?.code ?? null;
  } catch {
    return /"code"\s*:\s*"([A-Z]+(?:-[A-Z]+)*-\d{3})"/.exec(text)?.[1] ?? null;
  }
}

// What the transcript says: the session's init (model, Claude Code version),
// its result (turns, cost), the tools called and each refusal.
// A transcript may be cut short by a kill or a limit: what it does not hold
// is null on purpose, never a default, and the outcome (eval-lib
// passOutcome) and the pins read null as "not known".
export function summarizeTranscript(events) {
  const init = events.find((event) => event.type === 'system' && event.subtype === 'init') ?? null;
  const final = events.findLast((event) => event.type === 'result') ?? null;
  const toolsCalled = {};
  const refusals = [];
  for (const event of events) {
    const content = event.message?.content;
    if (!Array.isArray(content)) continue;
    for (const part of content) {
      if (part?.type === 'tool_use') toolsCalled[part.name] = (toolsCalled[part.name] ?? 0) + 1;
      if (part?.type === 'tool_result' && part.is_error) {
        const text = textOf(part.content);
        const code = refusalCode(text);
        refusals.push({ code, text: code ? undefined : text.slice(0, 300) });
      }
    }
  }
  return {
    model: init?.model ?? null,
    // Every model the session used, background ones too.
    modelsUsed: final?.modelUsage ? Object.keys(final.modelUsage) : [],
    claudeCodeVersion: init?.claude_code_version ?? null,
    // Null with no init event, or an init that does not say: either way
    // not the plan's `none` (billingFailure).
    billingSource: init === null ? null : billingSourceLabel(init.apiKeySource),
    final,
    turns: final?.num_turns ?? null,
    costUsd: final?.total_cost_usd ?? null,
    toolsCalled,
    refusals,
  };
}

// How long a server whose input broke is given to exit (#1424).
const INPUT_GRACE_MS = 2_000;

// A scripted MCP client: af-mcp started as a child of ours, with `args` and
// `env`, asked over stdio with no model. A server that does not start, or
// exits or breaks its pipe, fails every request waiting at once, and every
// later one: it never crashes the caller and never leaves it waiting out the
// 60 s. A refusal is thrown with its `code`. `start` is for the tests: it
// takes the place of spawning the server.
export function mcpClient({ command, args = [], env = process.env, clientName = 'scripted-check', start = spawn }) {
  const child = start(resolve(command), args, { env: planOnlyEnv(env).env, stdio: ['pipe', 'pipe', 'ignore'], windowsHide: true });
  const waiting = new Map();
  let next = 0;
  let gone = null;
  const failAll = (why) => {
    gone ??= why;
    for (const [, entry] of waiting) entry.fail(new Error(gone));
    waiting.clear();
  };
  child.on('error', (error) => failAll(`af-mcp: ${error.message}`));
  // A server that exits breaks its input, and the write that finds the pipe
  // broken (EPIPE) may be seen before the exit is (#1424): the exit is then
  // waited for, so the failure says the server exited. A server whose input
  // broke and that still runs after INPUT_GRACE_MS fails on its input.
  child.stdin.on('error', (error) => {
    if (gone || child.exitCode !== null || child.signalCode !== null) return;
    const timer = setTimeout(() => failAll(`af-mcp's input: ${error.message}`), INPUT_GRACE_MS);
    child.once('exit', () => clearTimeout(timer));
  });
  child.on('exit', (code, signal) => failAll(`af-mcp exited (${signal ?? code})`));
  createInterface({ input: child.stdout }).on('line', (line) => {
    let message;
    try {
      message = JSON.parse(line);
    } catch {
      return;
    }
    const entry = waiting.get(message.id);
    if (entry) {
      waiting.delete(message.id);
      entry.done(message);
    }
  });
  const write = (message) => {
    if (!gone && child.stdin.writable) child.stdin.write(`${JSON.stringify(message)}\n`);
  };
  const send = (method, params) =>
    new Promise((done, fail) => {
      if (gone) {
        fail(new Error(gone));
        return;
      }
      next += 1;
      const id = next;
      const timer = setTimeout(() => {
        waiting.delete(id);
        fail(new Error(`${method}: no answer in 60 s`));
      }, 60_000);
      waiting.set(id, {
        done: (message) => {
          clearTimeout(timer);
          done(message);
        },
        fail: (error) => {
          clearTimeout(timer);
          fail(error);
        },
      });
      write({ jsonrpc: '2.0', id, method, params });
    });
  // Fails closed: a JSON-RPC error, an answer with no result, or a result
  // whose text is missing or not JSON is thrown, never read as null.
  const tool = async (name, toolArgs) => {
    const answer = await send('tools/call', { name, arguments: toolArgs });
    if (answer.error !== undefined) {
      const error = new Error(`${name}: JSON-RPC error ${answer.error?.code}: ${answer.error?.message}`);
      error.rpc = answer.error;
      error.code = undefined;
      throw error;
    }
    const result = answer.result;
    if (result === null || typeof result !== 'object') throw new Error(`${name}: the answer has no result`);
    const text = Array.isArray(result.content) ? result.content[0]?.text : undefined;
    if (typeof text !== 'string') throw new Error(`${name}: the answer has no text`);
    let value;
    try {
      value = JSON.parse(text);
    } catch {
      throw new Error(`${name}: the answer's text is not JSON`);
    }
    if (result.isError) {
      const error = new Error(`${name} refused: ${value?.code ?? text.slice(0, 200)}`);
      error.code = typeof value?.code === 'string' ? value.code : null;
      throw error;
    }
    return value;
  };
  return {
    async start() {
      const answer = await send('initialize', { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: clientName, version: '1.0.0' } });
      if (answer.error !== undefined || answer.result === null || typeof answer.result !== 'object') throw new Error(`initialize: ${JSON.stringify(answer.error ?? answer)}`);
      write({ jsonrpc: '2.0', method: 'notifications/initialized' });
    },
    tool,
    send,
    stop: () => child.kill(),
  };
}
