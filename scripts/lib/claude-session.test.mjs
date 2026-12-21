// node --test scripts/lib/claude-session.test.mjs
import assert from 'node:assert/strict';
import { EventEmitter } from 'node:events';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { PassThrough } from 'node:stream';
import { test } from 'node:test';
import { billingFailure, isApiBillingVariable, killTree, mcpClient, planOnlyEnv, quoteForWindows, readTranscript, refusalCode, runClaude, summarizeTranscript } from './claude-session.mjs';

test('an argument is quoted as Windows programs read it', () => {
  assert.equal(quoteForWindows('plain'), '"plain"');
  assert.equal(quoteForWindows(''), '""');
  assert.equal(quoteForWindows('say "hi"'), '"say \\"hi\\""');
  assert.equal(quoteForWindows('C:\\path\\'), '"C:\\path\\\\"');
  assert.equal(quoteForWindows('a\\"b'), '"a\\\\\\"b"');
});

test("a refusal's code is read from af-mcp's answer", () => {
  assert.equal(refusalCode('{"code":"AF-MCP-006","meaning":"changed"}'), 'AF-MCP-006');
  assert.equal(refusalCode('Error: {"code": "AF-REVIEW-027", "x": 1} trailing'), 'AF-REVIEW-027');
  assert.equal(refusalCode('permission denied'), null);
});

test('a transcript gives its model, Claude Code version, turns, cost, tools and refusals', () => {
  const events = [
    { type: 'system', subtype: 'init', model: 'claude-sonnet-5-5', claude_code_version: '2.1.322' },
    { type: 'assistant', message: { content: [{ type: 'tool_use', name: 'mcp__assurance-forge__open_case' }] } },
    { type: 'user', message: { content: [{ type: 'tool_result', is_error: true, content: [{ type: 'text', text: '{"code":"AF-MCP-006"}' }] }] } },
    { type: 'assistant', message: { content: [{ type: 'tool_use', name: 'mcp__assurance-forge__open_case' }, { type: 'text', text: 'ok' }] } },
    { type: 'user', message: { content: [{ type: 'tool_result', is_error: true, content: 'not allowed' }] } },
    { type: 'result', subtype: 'success', num_turns: 4, total_cost_usd: 0.05, modelUsage: { 'claude-sonnet-5-5': {}, 'claude-haiku-5-5': {} } },
  ];
  const summary = summarizeTranscript(events);
  assert.equal(summary.model, 'claude-sonnet-5-5');
  assert.equal(summary.claudeCodeVersion, '2.1.322');
  assert.deepEqual(summary.modelsUsed, ['claude-sonnet-5-5', 'claude-haiku-5-5']);
  assert.equal(summary.turns, 4);
  assert.equal(summary.costUsd, 0.05);
  assert.deepEqual(summary.toolsCalled, { 'mcp__assurance-forge__open_case': 2 });
  assert.deepEqual(summary.refusals, [
    { code: 'AF-MCP-006', text: undefined },
    { code: null, text: 'not allowed' },
  ]);
});

test('a transcript cut short has no model and no result', () => {
  const summary = summarizeTranscript([]);
  assert.equal(summary.model, null);
  assert.equal(summary.final, null);
  assert.equal(summary.turns, null);
  assert.deepEqual(summary.modelsUsed, []);
});

// A stand-in for af-mcp: a Node script the client starts as its server.
function fakeServer(source) {
  const folder = mkdtempSync(join(tmpdir(), 'fake-mcp-'));
  const script = join(folder, 'server.mjs');
  writeFileSync(script, source);
  return { folder, script };
}
const answering = `
import { createInterface } from 'node:readline';
createInterface({ input: process.stdin }).on('line', (line) => {
  const message = JSON.parse(line);
  if (message.id === undefined) return;
  if (message.method === 'initialize') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: {} }));
  const name = message.params.name;
  if (name === 'crash') process.exit(3);
  if (name === 'rpc-error') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, error: { code: -32602, message: 'AF-MCP-011' } }));
  if (name === 'no-result') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id }));
  if (name === 'no-text') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: { content: [] } }));
  if (name === 'not-json') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: { content: [{ type: 'text', text: 'oops' }] } }));
  if (name === 'refuse') return console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: { isError: true, content: [{ type: 'text', text: JSON.stringify({ code: 'AF-REVIEW-021' }) }] } }));
  console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result: { content: [{ type: 'text', text: JSON.stringify({ sccg_version: '0.11.0' }) }] } }));
});
`;

test('the scripted client answers, and throws a refusal with its code', async () => {
  const { folder, script } = fakeServer(answering);
  const client = mcpClient({ command: process.execPath, args: [script] });
  try {
    await client.start();
    assert.deepEqual(await client.tool('status', {}), { sccg_version: '0.11.0' });
    await assert.rejects(client.tool('refuse', {}), (error) => error.code === 'AF-REVIEW-021' && /refused: AF-REVIEW-021/.test(error.message));
    // Fails closed: none of these is read as a value or as a refusal with a code.
    await assert.rejects(client.tool('rpc-error', {}), (error) => error.code === undefined && error.rpc.message === 'AF-MCP-011' && /JSON-RPC error -32602/.test(error.message));
    await assert.rejects(client.tool('no-result', {}), (error) => error.code === undefined && /has no result/.test(error.message));
    await assert.rejects(client.tool('no-text', {}), /has no text/);
    await assert.rejects(client.tool('not-json', {}), /not JSON/);
  } finally {
    client.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});

test('a server that exits fails every request at once, and every later one', async () => {
  const { folder, script } = fakeServer(answering);
  const client = mcpClient({ command: process.execPath, args: [script] });
  try {
    await client.start();
    const started = Date.now();
    await assert.rejects(Promise.all([client.tool('crash', {}), client.tool('status', {})]), /exited/);
    await assert.rejects(client.tool('status', {}), /exited/);
    assert.ok(Date.now() - started < 10_000, 'not left waiting out the 60 s');
  } finally {
    client.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});

// A stand-in for af-mcp's process, driven by the test: `initialize` is
// answered, and every other request is left to `onRequest` (#1424). On Linux
// a server that exits can break its input before its exit is seen; a real
// process cannot be made to do that here, nor on Windows at all.
function standIn(onRequest) {
  const child = new EventEmitter();
  child.exitCode = null;
  child.signalCode = null;
  child.stdout = new PassThrough();
  child.stdin = new EventEmitter();
  child.stdin.writable = true;
  child.stdin.write = (line) => {
    const message = JSON.parse(line);
    if (message.method === 'initialize') child.stdout.write(`${JSON.stringify({ jsonrpc: '2.0', id: message.id, result: {} })}\n`);
    else if (message.id !== undefined) onRequest(child);
  };
  child.exit = (code) => {
    child.exitCode = code;
    child.emit('exit', code, null);
  };
  child.kill = () => {};
  return child;
}

const broken = () => Object.assign(new Error('write EPIPE'), { code: 'EPIPE' });

test('a server that breaks its input as it exits is reported as exited', async () => {
  const child = standIn((child) => {
    child.stdin.emit('error', broken());
    setTimeout(() => child.exit(3), 50);
  });
  const client = mcpClient({ command: 'af-mcp', start: () => child });
  await client.start();
  await assert.rejects(Promise.all([client.tool('status', {}), client.tool('status', {})]), /af-mcp exited \(3\)/);
  await assert.rejects(client.tool('status', {}), /af-mcp exited \(3\)/);
});

test('a server that breaks its input and keeps running fails on its input, not after 60 s', async () => {
  const child = standIn((child) => child.stdin.emit('error', broken()));
  const client = mcpClient({ command: 'af-mcp', start: () => child });
  await client.start();
  const started = Date.now();
  await assert.rejects(client.tool('status', {}), /af-mcp's input: write EPIPE/);
  await assert.rejects(client.tool('status', {}), /af-mcp's input: write EPIPE/);
  assert.ok(Date.now() - started < 10_000, 'not left waiting out the 60 s');
});

test('a server that does not start fails start(), and crashes nothing', async () => {
  const client = mcpClient({ command: join(tmpdir(), 'no-such-af-mcp-here.exe') });
  await assert.rejects(client.start(), /af-mcp/);
  await assert.rejects(client.tool('status', {}), /af-mcp/);
  client.stop();
});

const billing = {
  ANTHROPIC_API_KEY: 'sk-secret',
  ANTHROPIC_AUTH_TOKEN: 'token-secret',
  ANTHROPIC_BASE_URL: 'https://example.invalid',
  anthropic_custom_headers: 'x',
  CLAUDE_CODE_USE_BEDROCK: '1',
  CLAUDE_CODE_USE_VERTEX: '1',
  CLAUDE_CODE_USE_FOUNDRY: '1',
};

test('the variables that would bill the API are removed, by name only', () => {
  const { env, removed } = planOnlyEnv({ ...billing, PATH: '/bin', DISABLE_AUTOUPDATER: '1', CLAUDE_CODE_OAUTH_TOKEN: 'plan' });
  assert.deepEqual(env, { PATH: '/bin', DISABLE_AUTOUPDATER: '1', CLAUDE_CODE_OAUTH_TOKEN: 'plan' });
  assert.deepEqual(removed, Object.keys(billing).sort());
  assert.ok(!JSON.stringify(removed).includes('secret'));
  assert.ok(isApiBillingVariable('ANTHROPIC_MODEL'));
  assert.ok(!isApiBillingVariable('CLAUDE_CODE_OAUTH_TOKEN'));
});

// A stand-in that prints the names of the variables it was given.
const printsEnv = `console.log(JSON.stringify({ type: 'env', names: Object.keys(process.env) }));`;

test('a claude session never sees them, whatever its caller passes', async () => {
  const { folder, script } = fakeServer(printsEnv);
  try {
    const transcriptPath = join(folder, 'transcript.jsonl');
    const ran = await runClaude({
      claudeCommand: process.execPath,
      args: [script],
      prompt: 'unused',
      cwd: folder,
      env: { ...process.env, ...billing },
      transcriptPath,
      stderrPath: join(folder, 'stderr.log'),
      timeoutMinutes: 1,
    });
    assert.equal(ran.exitCode, 0);
    const [{ names }] = readTranscript(transcriptPath);
    for (const name of Object.keys(billing)) assert.ok(!names.some((seen) => seen.toUpperCase() === name.toUpperCase()), name);
    assert.ok(names.some((seen) => seen.toUpperCase() === 'PATH'));
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

test("nor does a scripted client's af-mcp", async () => {
  const { folder, script } = fakeServer(`
import { createInterface } from 'node:readline';
createInterface({ input: process.stdin }).on('line', (line) => {
  const message = JSON.parse(line);
  if (message.id === undefined) return;
  const result = message.method === 'initialize' ? {} : { content: [{ type: 'text', text: JSON.stringify(Object.keys(process.env)) }] };
  console.log(JSON.stringify({ jsonrpc: '2.0', id: message.id, result }));
});
`);
  const client = mcpClient({ command: process.execPath, args: [script], env: { ...process.env, ...billing } });
  try {
    await client.start();
    const names = await client.tool('status', {});
    for (const name of Object.keys(billing)) assert.ok(!names.some((seen) => seen.toUpperCase() === name.toUpperCase()), name);
  } finally {
    client.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});

// Billing is checked, not only claimed (#1415, sixth review): the init
// event's apiKeySource must be the plan's `none`.
test("a session's apiKeySource is read, and anything but none is a billing failure", () => {
  const init = (extra) => [{ type: 'system', subtype: 'init', model: 'claude-sonnet-5-5', claude_code_version: '2.1.322', ...extra }];
  assert.equal(summarizeTranscript(init({ apiKeySource: 'none' })).billingSource, 'none');
  assert.equal(billingFailure(summarizeTranscript(init({ apiKeySource: 'none' }))), null);
  assert.match(billingFailure(summarizeTranscript(init({ apiKeySource: 'ANTHROPIC_API_KEY' }))), /apiKeySource "ANTHROPIC_API_KEY", not "none"/);
  // An init that does not say is not the plan either.
  assert.equal(summarizeTranscript(init({})).billingSource, null);
  assert.match(billingFailure(summarizeTranscript(init({}))), /apiKeySource null/);
  // Shown by its label only: a value Claude Code does not name is not kept.
  assert.equal(summarizeTranscript(init({ apiKeySource: 'sk-ant-something' })).billingSource, 'another source');
  assert.equal(summarizeTranscript(init({ apiKeySource: '/login managed key' })).billingSource, '/login managed key');
  // A session that never reached its init made no model call.
  assert.equal(billingFailure(summarizeTranscript([])), null);
});

test('onInit sees the init event as it arrives, and can stop the session there', async () => {
  const { folder, script } = fakeServer(`
console.log(JSON.stringify({ type: 'system', subtype: 'init', model: 'claude-sonnet-5-5', apiKeySource: '/login managed key' }));
setTimeout(() => console.log(JSON.stringify({ type: 'result', num_turns: 1 })), 30000);
`);
  try {
    const seen = [];
    const started = Date.now();
    const ran = await runClaude({
      claudeCommand: process.execPath,
      args: [script],
      prompt: 'unused',
      cwd: folder,
      transcriptPath: join(folder, 'transcript.jsonl'),
      stderrPath: join(folder, 'stderr.log'),
      timeoutMinutes: 1,
      onInit: (init, child) => {
        seen.push(init.apiKeySource);
        killTree(child);
      },
    });
    assert.deepEqual(seen, ['/login managed key']);
    assert.ok(Date.now() - started < 20000, 'killed at its init, not after its result');
    assert.notEqual(ran.exitCode, 0);
    assert.equal(summarizeTranscript(readTranscript(join(folder, 'transcript.jsonl'))).final, null);
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
