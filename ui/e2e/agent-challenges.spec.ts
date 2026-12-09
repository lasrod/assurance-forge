// When an agent may challenge (CR11 of the challenge round, G2): the page
// keeps the setting per user and hands it to the core as it starts, and the
// core refuses an agent's challenge the setting does not take. The agent is
// the scripted one of `?agents=fake`, whose calls go to the core itself.
// The setting's control in the Agents dialog is G3's: the tests set what
// the page keeps.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
  arguments: string[];
}

/** A call of the scripted agent Claude Code, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

async function opened(page: Page, kept: string | null) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  if (kept) await page.addInitScript((kept) => localStorage.setItem('assurance-forge.agent-challenges.v1', kept), kept);
  await page.goto(`/?sample=${SAMPLE}&agents=fake`);
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge!))?.revision).toBe(1);
  // The page hands the setting over before it turns the link on: once on,
  // the core has it.
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.setting().on)).toBe(true);
}

/** A challenge of G3 by the scripted agent, in the pass of its profile that has SU.1. */
async function challenge(page: Page): Promise<Reply> {
  const read = await call(page, 'review_packet', { node: 'G3' });
  expect(read.code).toBeNull();
  const packet = read.answer as { packet_ref: string; packet: { passes: Array<{ id: string; guideline_ids: string[] }> } };
  const pass = packet.packet.passes.find((each) => each.guideline_ids.includes('SU.1'));
  expect(pass).toBeDefined();
  return call(page, 'file_finding', {
    packet: packet.packet_ref,
    pass: pass!.id,
    guidelines: ['SU.1'],
    problem: 'The claim may not hold in rain.',
    doubt: 'rebutting',
  });
}

for (const [kept, setting] of [
  [null, 'whenAsked'],
  ['never', 'never'],
] as const) {
  test(`an agent's challenge is refused as the setting kept says (${setting})`, async ({ page }) => {
    await opened(page, kept);
    const reply = await challenge(page);
    expect(reply.code).toBe('AF-MCP-029');
    expect(reply.arguments).toEqual([setting, 'G3']);
  });
}

test('with the setting kept at While it builds, an agent challenges at any time', async ({ page }) => {
  await opened(page, 'whileBuilding');
  const reply = await challenge(page);
  expect(reply.code).toBeNull();
  const review = await call(page, 'review');
  const findings = (review.answer as { findings: Array<{ id: string; doubt?: string }> }).findings;
  expect(findings.map((finding) => finding.doubt)).toEqual(['rebutting']);
});
