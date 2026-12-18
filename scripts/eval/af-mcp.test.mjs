// node --test scripts/eval/af-mcp.test.mjs, with AF_MCP naming an af-mcp
// build (target/debug/af-mcp): the parts of the eval that need a real
// af-mcp. Skipped without one, as in CI's Scripts job, which builds none.
import assert from 'node:assert/strict';
import { cpSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { mcpClient } from '../lib/claude-session.mjs';
import { allTreeRows, planNodes } from './eval-lib.mjs';

const afMcp = process.env.AF_MCP;
const samples = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..', 'testdata', 'sacm');

test('every node of a sample deeper than argument_tree lists at once', { skip: afMcp ? false : 'set AF_MCP to an af-mcp build' }, async () => {
  const folder = mkdtempSync(join(tmpdir(), 'eval-tree-'));
  cpSync(join(samples, 'open-autonomy-safety-case.updated.v2.sacm.xmi'), join(folder, 'oasc.sacm.xmi'));
  const client = mcpClient({ command: afMcp, args: ['--allow', folder], env: { ...process.env, ASSURANCE_FORGE_INSTANCES: mkdtempSync(join(tmpdir(), 'eval-instances-')) } });
  try {
    await client.start();
    await client.tool('open_case', { path: 'oasc.sacm.xmi' });
    const rows = await allTreeRows((args) => client.tool('argument_tree', args), 6);
    // Eight levels deep: more than the default of 3 below a root, and more
    // than the most argument_tree lists at once (6).
    assert.equal(Math.max(...rows.map((row) => row.level)), 8);
    const once = (await client.tool('argument_tree', { depth: 6 })).rows;
    assert.ok(rows.length > once.length, `${rows.length} rows, ${once.length} at once`);
    // Each row's level is one more than its parent's or less: none skipped.
    for (let at = 1; at < rows.length; at += 1) assert.ok(rows[at].level <= rows[at - 1].level + 1, `row ${at}`);
    assert.equal(rows.length, 88);
    // Every node plans from its real packet, which fails closed on a
    // packet without passes or a pass without guidelines: none is refused.
    const { nodes, skipped } = await planNodes({ path: 'oasc', wanted: [], rows, packet: (id) => client.tool('review_packet', { node: id, passes_only: true }) });
    assert.ok(nodes.length > 0);
    assert.ok(nodes.every((node) => node.passes.length > 0 && node.passes.every((pass) => pass.guidelines.length > 0)));
    assert.ok(skipped.every((entry) => ['AF-REVIEW-021', 'AF-REVIEW-040'].includes(entry.why)));
  } finally {
    client.stop();
    rmSync(folder, { recursive: true, force: true });
  }
});
