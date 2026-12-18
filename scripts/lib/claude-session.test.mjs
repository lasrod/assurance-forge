// node --test scripts/lib/claude-session.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { quoteForWindows, refusalCode, summarizeTranscript } from './claude-session.mjs';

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
