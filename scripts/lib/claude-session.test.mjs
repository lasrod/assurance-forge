// node --test scripts/lib/claude-session.test.mjs
import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { mcpClient, quoteForWindows, refusalCode, summarizeTranscript } from './claude-session.mjs';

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

test('a server that does not start fails start(), and crashes nothing', async () => {
  const client = mcpClient({ command: join(tmpdir(), 'no-such-af-mcp-here.exe') });
  await assert.rejects(client.start(), /af-mcp/);
  await assert.rejects(client.tool('status', {}), /af-mcp/);
  client.stop();
});
