// A change file and what it affects, in the overview (#1489): opened from
// the Review menu, shown over the pictures, followed by edits, and closed.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const BASELINE = fileURLToPath(new URL('../../testdata/changes/braking-baseline-4.3.changes.json', import.meta.url));

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const overview = (page: Page) => page.getByTestId('overview');
const group = (page: Page, name: string) => overview(page).getByRole('region', { name, exact: true });
const choice = (page: Page, name: string) => page.getByRole('radio', { name, exact: true });

async function opened(page: Page, lang = 'en', sample = 'assurance-forge-braking-example.sacm.xmi') {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${lang}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Review ▸ Open Change File…, and the file chosen. */
async function change(page: Page, file: Parameters<ReturnType<Page['getByTestId']>['setInputFiles']>[0] = BASELINE) {
  const chooser = page.waitForEvent('filechooser');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Change File…' }).click();
  await (await chooser).setFiles(file);
}

test('a change file shows the reports to look at again, why, and what is not known', async ({ page }) => {
  await opened(page);
  await change(page);
  const head = group(page, 'What changed: Design baseline 4.3');
  await expect(head).toContainText('Made 2027-02-09');
  await expect(head.getByRole('heading')).toBeFocused();
  await expect(group(page, 'Changed').getByRole('listitem').first()).toContainText('4.2 → 4.3');
  const again = group(page, 'Evidence to look at again');
  await expect(again).toContainText('5 reports, cited by 11 evidence items');
  await expect(again).toContainText('14 goals rest on them');
  await expect(group(page, 'Not affected').getByRole('button', { name: /RR-31/ })).toBeVisible();
  await expect(group(page, 'Not known')).toContainText('2 reports');
  await expect(group(page, 'Not known')).toContainText('Nothing says what they cover');
  await expect(overview(page)).toContainText('Rests on it: G1');
  await expect(page.getByText('Design baseline 4.3: 5 reports to look at again, 2 reports not known.')).toBeAttached();

  // A report says what of it changed, and leads to the evidence that cites it.
  const report = again.getByRole('button', { name: /FIT-07/ });
  await expect(report).toContainText('for G3, G6');
  await report.click();
  await expect(again).toContainText('New processor and its software');
  await again.getByRole('button', { name: /^Sn1/ }).click();
  await expect(overview(page)).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn1');

  // It is held still, and the case has nothing to save.
  await choice(page, 'Overview').check();
  await expect(again).toBeVisible();
  await choice(page, 'Review').check();
  await expect(group(page, 'Reviewed with SCCG')).toBeVisible();
  await expect(again).toHaveCount(0);
  await choice(page, 'What changed').check();
  await expect(again).toBeVisible();

  await page.getByRole('button', { name: 'Close Change File' }).click();
  await expect(head).toHaveCount(0);
  await expect(overview(page).getByRole('heading', { name: 'To resolve' })).toBeFocused();
});

test('a report is decided on in the review: still valid with its reason takes its marks away', async ({ page }) => {
  await opened(page);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  await expect(again).toContainText('0 of 5 decided');
  const report = again.getByRole('button', { name: /DFA-03/ });
  await report.click();
  const decision = again.getByRole('group', { name: 'Decision' });
  // Not without the reason, which it says.
  const valid = decision.getByRole('button', { name: 'Still valid' });
  await expect(valid).toHaveAttribute('aria-disabled', 'true');
  await valid.click({ force: true });
  await expect(again).toContainText('0 of 5 decided');
  await decision.getByRole('textbox', { name: 'Reason' }).fill('The supplies are the same.');
  await valid.click();
  await expect(again).toContainText('1 of 5 decided');
  await expect(report).toContainText('Still valid');
  await expect(report).toBeFocused();
  await expect(again).toContainText('The supplies are the same.');
  await expect(page.getByText('Dependent failure analysis DFA-03: Still valid.')).toBeAttached();
  // G5 rested on it alone: one goal fewer.
  await expect(again).toContainText('13 goals rest on those not settled');
  await expect(overview(page)).toContainText('Look at again: Sn1');
  // The case is unchanged, the review is not.
  expect((await hook(page)).revision).toBe(1);
  await expect(page.getByText('Review not saved')).toBeVisible();

  // Decided again: its reason is there to change, and needing evidence keeps the marks.
  await again.getByRole('button', { name: 'Decide Again' }).click();
  await expect(decision.getByRole('textbox', { name: 'Reason' })).toBeFocused();
  await expect(decision.getByRole('textbox', { name: 'Reason' })).toHaveValue('The supplies are the same.');
  await decision.getByRole('button', { name: 'Needs an update' }).click();
  await expect(report).toContainText('Needs an update');
  await expect(again).toContainText('14 goals rest on them');
  // Escape leaves the decision as it is; taking it back asks for one again.
  await again.getByRole('button', { name: 'Decide Again' }).click();
  // It has the focus a frame later.
  await expect(decision.getByRole('textbox', { name: 'Reason' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(report).toBeFocused();
  await expect(report).toContainText('Needs an update');
  await decision.getByRole('button', { name: 'Take Back Decision' }).click();
  await expect(again).toContainText('0 of 5 decided');
  await expect(report).toContainText('for G5');

  await page.addScriptTag({ path: AXE });
  const found = await page.evaluate(async () => {
    const { axe } = window as unknown as { axe: { run: (on: string) => Promise<{ violations: { id: string }[] }> } };
    return (await axe.run('[data-testid="overview"]')).violations.map((each) => each.id);
  });
  expect(found).toEqual([]);
});

test('a reason typed is kept while its evidence is looked at, and is not one for another change', async ({ page }) => {
  await opened(page);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  const report = again.getByRole('button', { name: /DFA-03/ });
  const reason = again.getByRole('group', { name: /^Decision .*DFA-03/ }).getByRole('textbox', { name: 'Reason' });
  await report.click();
  await reason.fill('The supplies are the same.');
  await report.click();
  await expect(reason).toHaveCount(0);
  await report.click();
  await expect(reason).toHaveValue('The supplies are the same.');
  await choice(page, 'Diagram').check();
  await choice(page, 'Overview').check();
  await expect(reason).toHaveValue('The supplies are the same.');

  const later = JSON.parse(readFileSync(BASELINE, 'utf8').replaceAll('4.3', '4.4'));
  await change(page, { name: 'later.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(later)) });
  await expect(group(page, 'Changed')).toContainText('4.4');
  await report.click();
  await expect(reason).toHaveValue('');
});

test('pressed twice, a decision keeps the reason it was given', async ({ page }) => {
  await opened(page);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  await again.getByRole('button', { name: /FIT-07/ }).click();
  await again.getByRole('textbox', { name: 'Reason' }).fill('The relay is new.');
  await again.getByRole('button', { name: 'Needs an update' }).dblclick();
  await expect(again).toContainText('1 of 5 decided');
  await expect(again.getByRole('button', { name: 'Decide Again' })).toBeVisible();
  await expect(again.getByText('The relay is new.')).toBeVisible();
});

test('the focus stays in the overview when an edit takes the report that has it away', async ({ page }) => {
  await opened(page);
  await choice(page, 'Overview').check();
  await change(page);
  const again = group(page, 'Evidence to look at again');
  // Sn3 alone cites DFA-03: removed, brought back, and removed again with the focus on the report.
  await choice(page, 'Diagram').check();
  await page.getByRole('treeitem', { name: /Dependent failure analysis/ }).click();
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page)).revision).toBe(2);
  await page.keyboard.press('Control+z');
  await expect.poll(async () => (await hook(page)).revision).toBe(3);
  await choice(page, 'Overview').check();
  const report = again.getByRole('button', { name: /DFA-03/ });
  await report.focus();
  await page.keyboard.press('Control+y');
  await expect(report).toHaveCount(0);
  await expect(again.locator(':focus')).toHaveCount(1);
});

test('a file that is not a change file is refused with why, and leaves the one held', async ({ page }) => {
  await opened(page);
  await change(page, { name: 'other.json', mimeType: 'application/json', buffer: Buffer.from('{"format":"other"}') });
  await expect(page.getByText('The change file was not opened. It is another kind of file.')).toBeVisible();
  await expect(overview(page)).toHaveCount(0);
  await change(page);
  await expect(group(page, 'Evidence to look at again')).toBeVisible();
  await change(page, { name: 'later.json', mimeType: 'application/json', buffer: Buffer.from('{"format":"assurance-forge-changes","version":2}') });
  await expect(page.getByText('It is of a version of the format that is not supported: 2.')).toBeVisible();
  // Held still by the core: read again once the overview is back.
  await choice(page, 'Diagram').check();
  await choice(page, 'Overview').check();
  await expect(group(page, 'Evidence to look at again')).toContainText('5 reports');
});

test('a large case has a column for each mark, all within a narrow window, and says what is not known', async ({ page }) => {
  await opened(page, 'en', 'modular-large.sacm.xmi');
  await page.setViewportSize({ width: 700, height: 900 });
  await change(page);
  await expect(group(page, 'Not known')).toContainText(/\d+ other elements/);
  await expect(group(page, 'Not known')).not.toContainText('0 reports');
  const table = overview(page).getByRole('table', { name: 'The modules' });
  await expect(table.getByRole('columnheader', { name: 'Not known', exact: true })).toBeVisible();
  const heading = table.getByRole('columnheader', { name: 'Rests on unknowns' });
  await expect(heading).toBeVisible();
  const [box, view] = [await heading.boundingBox(), await overview(page).boundingBox()];
  expect(box!.x + box!.width).toBeLessThanOrEqual(view!.x + view!.width);
  // And the modules' names keep the room to be read.
  expect((await table.getByRole('columnheader', { name: 'Module' }).boundingBox())!.width).toBeGreaterThan(180);
});

for (const theme of ['light', 'dark'] as const) {
  test(`what a change affects has no accessibility violation, ${theme}`, async ({ page }) => {
    await page.emulateMedia({ colorScheme: theme });
    await opened(page);
    await change(page);
    await group(page, 'Evidence to look at again').getByRole('button', { name: /FIT-07/ }).click();
    await page.addScriptTag({ path: AXE });
    const found = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run: (on: string) => Promise<{ violations: { id: string; nodes: { html: string }[] }[] }> } }).axe;
      return (await axe.run('[data-testid="overview"]')).violations.map((each) => `${each.id}: ${each.nodes.map((node) => node.html).join(' ')}`);
    });
    expect(found).toEqual([]);
  });
}

interface Reply {
  answer: Record<string, unknown> | null;
  code: string | null;
}

/** A call of the scripted agent Claude Code, answered on the core. */
const call = (page: Page, tool: string, args: Record<string, unknown> = {}) =>
  page.evaluate(([tool, args]) => window.__assuranceForgeAgents!.call('Claude Code', 's1', tool, args) as Promise<Reply>, [tool, args] as const);

/** What the agent suggests of the report named, from what `change_impact` gave it. */
async function suggest(page: Page, name: string, verdict: string, reason: string) {
  // Choosing a file starts an asynchronous read. The agent can ask once it is open.
  await expect(group(page, 'What changed: Design baseline 4.3')).toBeAttached();
  const read = await call(page, 'change_impact');
  expect(read.code).toBeNull();
  const report = (read.answer as { reports: { report: string; name: string; question?: string }[] }).reports.find((each) => each.name.includes(name))!;
  expect((await call(page, 'suggest_decision', { report: report.report, question: report.question, verdict, reason })).code).toBeNull();
}

async function withAgent(page: Page, height = 900) {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await page.setViewportSize({ width: 1440, height });
  await page.goto('/?sample=assurance-forge-braking-example.sacm.xmi&lang=en&agents=fake');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

test('an agent suggests a decision, which decides nothing until the person accepts it (WC11)', async ({ page }) => {
  await withAgent(page);
  expect((await call(page, 'change_impact')).code).toBe('AF-MCP-050');
  await change(page);
  const again = group(page, 'Evidence to look at again');
  await suggest(page, 'DFA-03', 'still_valid', 'Section 4 examines the supplies, which 4.3 keeps.');
  await suggest(page, 'FIT-07', 'needs_update', 'The faults were injected into the processor that 4.3 replaces.');
  await expect(page.getByTestId('status')).toContainText('Claude Code suggested a decision on');

  // Nothing is decided, and its marks stay.
  await expect(again).toContainText('0 of 5 decided, 2 suggested by an agent');
  await expect(again).toContainText('14 goals rest on them');
  const report = again.getByRole('button', { name: /DFA-03/ });
  await expect(report).toContainText('Suggested: Still valid');
  await report.click();
  const suggestion = again.getByRole('group', { name: /^Suggested by Claude Code .*DFA-03/ });
  await expect(suggestion).toContainText('Section 4 examines the supplies');
  for (const theme of ['light', 'dark'] as const) {
    await page.emulateMedia({ colorScheme: theme });
    // Switching the system theme on an open overview starts CSS transitions.
    // Check each theme's final colours, including the selected segment.
    await page.getByTestId('overview').evaluate(async (overview) => {
      const transitions = overview.getAnimations({ subtree: true }).filter((animation) => animation instanceof CSSTransition);
      await Promise.allSettled(transitions.map((animation) => animation.finished));
    });
    await page.addScriptTag({ path: AXE });
    const found = await page.evaluate(async () => {
      const axe = (window as unknown as { axe: { run: (on: string) => Promise<{ violations: { id: string; nodes: { html: string }[] }[] }> } }).axe;
      return (await axe.run('[data-testid="overview"]')).violations.map((each) => `${each.id}: ${each.nodes.map((node) => node.html).join(' ')}`);
    });
    expect(found).toEqual([]);
  }

  // Accepted, it is the person's decision, and says whose words it has.
  await suggestion.getByRole('button', { name: 'Accept Suggestion' }).click();
  await expect(again).toContainText('1 of 5 decided, 1 suggested by an agent');
  await expect(report).toBeFocused();
  await expect(report).toContainText('Still valid');
  await expect(suggestion).toHaveCount(0);
  await expect(again).toContainText('Suggested by Claude Code');
  await expect(again).toContainText(/Accepted by Rin, \d/);
  await expect(again).toContainText('13 goals rest on those not settled');
  // Taken back, it waits again.
  await again.getByRole('button', { name: 'Take Back Decision' }).click();
  await expect(suggestion).toBeVisible();

  // What was typed is not lost by accepting: there again when that is taken back.
  const reason = again.getByRole('group', { name: /^Decision .*DFA-03/ }).getByRole('textbox', { name: 'Reason' });
  await reason.fill('My own.');
  const accept = suggestion.getByRole('button', { name: 'Accept Suggestion' });
  await accept.click();
  await expect(suggestion).toHaveCount(0);
  await again.getByRole('button', { name: 'Take Back Decision' }).click();
  await expect(reason).toHaveValue('My own.');

  // Another in its place under the focus is said each time, and a press meant for the first accepts nothing.
  await expect(accept).toHaveAccessibleDescription(/Section 4 examines the supplies/);
  await accept.focus();
  await suggest(page, 'DFA-03', 'needs_update', 'Second.');
  await expect(suggestion.getByRole('alert')).toContainText('The suggestion changed: Needs an update.');
  const said = await suggestion.getByRole('alert').elementHandle();
  await suggest(page, 'DFA-03', 'needs_update', 'Third.');
  await expect(suggestion).toContainText('Third.');
  expect(await said?.evaluate((each) => each.isConnected)).toBe(false);
  await expect(accept).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(suggestion.getByRole('alert')).toContainText('Accept it again');
  await expect(again).toContainText('0 of 5 decided, 2 suggested by an agent');
  await expect(accept).toBeFocused();

  // Dismissed, what was typed stays, and it is still to be decided.
  await suggestion.getByRole('button', { name: 'Dismiss Suggestion' }).click();
  await expect(suggestion).toHaveCount(0);
  await expect(reason).toBeFocused();
  await expect(reason).toHaveValue('My own.');
  await expect(again).toContainText('0 of 5 decided, 1 suggested by an agent');
  await again.getByRole('group', { name: /^Decision .*DFA-03/ }).getByRole('button', { name: 'Still valid' }).click();
  await expect(again).toContainText('1 of 5 decided');
  await expect(again).not.toContainText('Suggested by Claude Code');
  expect((await hook(page)).revision).toBe(1);
});

test('a suggestion for another change is listed apart, read and dismissed, with no change file too (#1551)', async ({ page }) => {
  await withAgent(page);
  await change(page);
  await suggest(page, 'DFA-03', 'still_valid', 'Section 4 examines the supplies.');
  await suggest(page, 'FIT-07', 'needs_update', 'The processor is replaced.');
  await suggest(page, 'CL-4.2', 'needs_update', 'FG6 stops at 4.2.');
  const others = group(page, 'Other suggested decisions');
  await expect(group(page, 'Evidence to look at again')).toContainText('3 suggested by an agent');
  await expect(others).toHaveCount(0);

  const file = readFileSync(BASELINE, 'utf8').replaceAll('"4.3"', '"4.4"').replace('Design baseline 4.3', 'Design baseline 4.4');
  await change(page, { name: 'baseline-4.4.changes.json', mimeType: 'application/json', buffer: Buffer.from(file) });
  await expect(group(page, 'What changed: Design baseline 4.4')).toBeVisible();
  await expect(others).toContainText('3 suggested by an agent');
  await expect(group(page, 'Evidence to look at again')).not.toContainText('suggested by an agent');
  const report = others.getByRole('button', { name: /DFA-03/ });
  await expect(report).toContainText('Design baseline 4.3');
  await report.click();
  const said = others.getByRole('group', { name: /^Suggested by Claude Code .*DFA-03/ });
  await expect(said).toContainText('Still valid');
  await expect(said).toContainText('Section 4 examines the supplies.');
  await expect(others).toContainText('4.2 → 4.3');
  await page.addScriptTag({ path: AXE });
  expect(
    await page.evaluate(async () => {
      const { axe } = window as unknown as { axe: { run: (on: string) => Promise<{ violations: { id: string }[] }> } };
      return (await axe.run('[data-testid="overview"]')).violations.map((each) => each.id);
    }),
  ).toEqual([]);
  await said.getByRole('button', { name: 'Dismiss Suggestion' }).press('Enter');
  // To the row in its place, none passed over; the last gone, to the one before.
  await expect(others).toContainText('2 suggested by an agent');
  await expect(others).not.toContainText('DFA-03');
  await expect(others.getByRole('button', { name: /FIT-07/ })).toBeFocused();
  await others.getByRole('button', { name: /CL-4\.2/ }).click();
  await others.getByRole('button', { name: 'Dismiss Suggestion' }).press('Enter');
  await expect(others).toContainText('1 suggested by an agent');
  await expect(others.getByRole('button', { name: /FIT-07/ })).toBeFocused();

  // With no change file they wait there still.
  await page.getByRole('button', { name: 'Close Change File' }).click();
  await expect(others).toContainText('1 suggested by an agent');
  await others.getByRole('button', { name: /FIT-07/ }).click();
  await others.getByRole('button', { name: 'Dismiss Suggestion' }).press('Enter');
  await expect(others).toHaveCount(0);
  await expect(overview(page).getByRole('heading', { name: 'To resolve' })).toBeFocused();
});

test('what is typed in stays where it is when a suggestion arrives above it (#1552)', async ({ page }) => {
  await withAgent(page, 600);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  await again.getByRole('button', { name: /FIT-07/ }).click();
  await again.getByRole('button', { name: /DFA-03/ }).click();
  const reason = again.getByRole('group', { name: /^Decision .*DFA-03/ }).getByRole('textbox', { name: 'Reason' });
  await reason.fill('My own');
  const top = () => reason.evaluate((field) => Math.round(field.getBoundingClientRect().top));
  const long = 'Section 4 examines the supplies, which 4.3 keeps. '.repeat(12);
  // Over it, longer, and in the report above, out of sight.
  for (const [name, says] of [['DFA-03', 'Short.'], ['DFA-03', long], ['FIT-07', long], ['FIT-07', 'Short.']] as const) {
    const was = await top();
    await suggest(page, name, 'needs_update', says);
    await expect(again.getByRole('group', { name: new RegExp(`^Suggested by Claude Code .*${name}`) })).toContainText(says.trim());
    // Once the browser has settled its own scrolling too.
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    expect(Math.abs((await top()) - was), `${name} ${says.length}`).toBeLessThanOrEqual(1);
  }
  await expect(reason).toBeFocused();
  await expect(reason).toHaveValue('My own');
});

test('nor in a list shown whole, which scrolls by itself (#1552)', async ({ page }) => {
  await withAgent(page);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  // As it is of seven reports or more.
  const list = again.locator('.af-overview-items');
  await list.evaluate((each) => each.setAttribute('data-all', 'true'));
  await again.getByRole('button', { name: /DFA-03/ }).click();
  const reason = again.getByRole('group', { name: /^Decision .*DFA-03/ }).getByRole('textbox', { name: 'Reason' });
  await reason.fill('My own');
  // At its top, where the browser holds nothing by itself.
  await list.evaluate((each) => each.scrollTo(0, 0));
  const places = () =>
    reason.evaluate((field) => {
      const [at, box] = [field.getBoundingClientRect(), field.closest('.af-overview-items')!.getBoundingClientRect()];
      return { top: Math.round(at.top), list: Math.round(box.top), seen: at.top >= box.top && at.bottom <= box.bottom };
    });
  const was = await places();
  expect(was.seen).toBe(true);
  await suggest(page, 'DFA-03', 'needs_update', 'Section 4 examines the supplies, which 4.3 keeps. '.repeat(12));
  await expect(again.getByRole('group', { name: /^Suggested by Claude Code .*DFA-03/ })).toBeAttached();
  await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  expect(await places()).toEqual(was);
  await expect(reason).toBeFocused();
});

test('an unnamed report is identified by its artifact and citing Solutions, including after a decision', async ({ page }) => {
  const sample = fileURLToPath(new URL('../../testdata/sacm/assurance-forge-braking-example.sacm.xmi', import.meta.url));
  const xml = readFileSync(sample, 'utf8').replace('<name lang="en" content="Fault injection test report FIT-07" />', '<name />');
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'unnamed.sacm', mimeType: 'application/xml', buffer: Buffer.from(xml) });
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await change(page);
  const again = group(page, 'Evidence to look at again');
  const report = again.getByRole('button', { name: /ART_FIT/ });
  await expect(report).toContainText('Cited by Sn1, Sn4');
  await report.click();
  await again.getByRole('button', { name: 'Needs an update' }).click();
  await expect(report).toContainText('Needs an update');
  await expect(page.getByTestId('status')).toContainText('ART_FIT: Needs an update.');
});
