// An agent challenges with no request and nothing to set (CR17 of the
// challenge round): its challenge is taken, and a counter goal it proposes
// waits for the user. The agent is the scripted one of `?agents=fake`, whose
// calls go to the core itself.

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

async function opened(page: Page) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.goto(`/?sample=${SAMPLE}&agents=fake`);
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge!))?.revision).toBe(1);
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
    guideline: 'SU.1',
    problem: 'The claim may not hold in rain.',
    doubt: 'rebutting',
  });
}

test('an agent challenges with no request, and its counter goal waits for the user', async ({ page }) => {
  await opened(page);
  const reply = await challenge(page);
  expect(reply.code).toBeNull();
  const review = await call(page, 'review');
  const findings = (review.answer as { findings: Array<{ id: string; doubt?: string }> }).findings;
  expect(findings.map((finding) => finding.doubt)).toEqual(['rebutting']);
  const overview = (await call(page, 'case_overview')).answer as { of: { state: string } };
  const proposed = await call(page, 'propose', {
    commands: [{ command: 'challenge', at: 'G3', line: null, kind: 'Goal' }],
    state: overview.of.state,
  });
  expect(proposed.code).toBeNull();
  const waiting = (await call(page, 'review')).answer as { proposals: Array<{ id: string; status: string }> };
  expect(waiting.proposals.map((proposal) => [proposal.id, proposal.status])).toEqual([['P1', 'open']]);
  // The case is as it was: only the user accepts.
  expect(await page.evaluate(() => window.__assuranceForge!.revision)).toBe(1);
});
