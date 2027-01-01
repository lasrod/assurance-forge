// Review packets (milestone 4, step 3, G3; PK6, PK7, PK8): a node's packet
// from Element Properties, each package with its state and what it holds,
// several parents and strategies listed, inherited context up every path,
// the pre-checks, Copy as JSON with the user's intent; a pass marked as
// having found nothing, taken away by a finding filed in it, stale when the
// node changes; the closing question and the recovery copy counting marks;
// and Japanese.

import { expect, test, type Page } from '@playwright/test';
import { toggletipSaid } from './patterns';
import { copies, crash } from './recovery-copies';

const SAMPLE = 'review-packets.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const dialog = (page: Page) => page.getByTestId('packet-dialog');
const pkg = (page: Page, id: string) => dialog(page).locator(`[data-package="${id}"]`);
const pass = (page: Page, id: string) => page.locator(`[data-testid="element-review-pass"][data-pass="${id}"]`);
/** Where a pass stands, as its row in Element Properties says under its name (#1305). */
const standing = (page: Page, id: string) => pass(page, id).getByTestId('element-review-pass-standing');
const packetPass = (page: Page, id: string) => dialog(page).locator(`[data-testid="packet-pass"][data-pass="${id}"]`);

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  // The packet is offered in View ▸ Development mode (DL18), kept per user.
  await page.addInitScript(() => localStorage.setItem('assurance-forge.development.v1', 'true'));
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function packetOf(page: Page, name: RegExp, id: string) {
  await select(page, name, id);
  await page.getByTestId('element-review-packet').click();
  await expect(dialog(page)).toBeVisible();
  await expect(dialog(page).getByTestId('packet-profile')).toBeVisible();
}

async function close(page: Page) {
  await page.getByRole('dialog').getByRole('button', { name: /^(Close|閉じる)$/ }).click();
  await expect(dialog(page)).toHaveCount(0);
}

test('the top claim’s packet: its profile, passes, packages and pre-checks', async ({ page }) => {
  await opened(page);
  await packetOf(page, /\bG1( ?[,、]|$)/, 'G1');
  await expect(page.getByRole('dialog')).toContainText('Review packet of Goal G1');
  await expect(dialog(page).getByTestId('packet-profile')).toContainText('Claim review · GSN Goal · SCCG 0.19.0');
  await expect(dialog(page).getByTestId('packet-pass')).toHaveCount(4);
  await expect(packetPass(page, 'wording')).toContainText('Not reviewed');
  // The selected claim, as the case has it.
  await expect(pkg(page, 'SELECTED_CLAIM')).toHaveAttribute('data-state', 'available');
  await expect(pkg(page, 'SELECTED_CLAIM')).toContainText('The AEB function is acceptably safe within its ODD.');
  // A top claim has no parent: empty, a fact about the case.
  await expect(pkg(page, 'PARENT')).toHaveAttribute('data-state', 'empty');
  await expect(pkg(page, 'PARENT').getByTestId('packet-package-state')).toHaveText('Empty');
  // Its Strategy, with the justification attached to it.
  await expect(pkg(page, 'STRATEGY')).toContainText('S1');
  await expect(pkg(page, 'STRATEGY')).toContainText('The safety plan requires an argument over hazards.');
  // The terms its text uses, with their definitions.
  await expect(pkg(page, 'PROJECT_GLOSSARY')).toContainText('AEB — Braking the vehicle applies by itself');
  // No carrier in SACM for these.
  await expect(pkg(page, 'EVIDENCE_BASIS')).toHaveAttribute('data-state', 'not_implemented');
  await expect(pkg(page, 'EVIDENCE_BASIS').getByTestId('packet-package-reason')).toHaveText('The case has no place for this in SACM, so it is not sent.');
  // The pre-checks, all clear.
  await expect(dialog(page).getByTestId('packet-precheck')).toHaveCount(3);
  await expect(dialog(page).locator('[data-testid="packet-precheck"][data-result="clear"]')).toHaveCount(3);
  await close(page);
});

test('several parents and strategies are listed, and every pre-check runs, EV.10’s included', async ({ page }) => {
  await opened(page);
  await packetOf(page, /\bG4( ?[,、]|$)/, 'G4');
  // SCCG 0.12.0 lists every parent, each with its relationship.
  await expect(pkg(page, 'PARENT')).toHaveAttribute('data-state', 'available');
  await expect(pkg(page, 'PARENT')).toContainText('S2');
  await expect(pkg(page, 'PARENT')).toContainText('S3');
  await expect(pkg(page, 'PARENT')).toContainText('relationship_type: SupportedBy');
  // Its inherited context is walked up every path, each item saying how
  // far up and through which parents (#1397, L2a): C2, on G3, through both.
  await expect(pkg(page, 'INHERITED_CONTEXT')).toHaveAttribute('data-state', 'available');
  await expect(pkg(page, 'INHERITED_CONTEXT').getByTestId('packet-package-reason')).toHaveCount(0);
  await expect(pkg(page, 'INHERITED_CONTEXT')).toContainText('distance: 2');
  await expect(pkg(page, 'INHERITED_CONTEXT')).toContainText('through: S2S3');
  await close(page);
  await packetOf(page, /\bG3( ?[,、]|$)/, 'G3');
  await expect(pkg(page, 'STRATEGY')).toHaveAttribute('data-state', 'available');
  await expect(pkg(page, 'STRATEGY')).toContainText('S2');
  await expect(pkg(page, 'STRATEGY')).toContainText('S3');
  await expect(pkg(page, 'STRATEGY')).toContainText('strategy_context');
  await expect(dialog(page).locator('[data-testid="packet-precheck"][data-result="not_run"]')).toHaveCount(0);
  await close(page);
  // Evidence: what it cites, and a whole report as a candidate.
  await packetOf(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await expect(pkg(page, 'EVIDENCE_ITEM')).toContainText('reports/vr-04-rev-c.pdf');
  await expect(pkg(page, 'EVIDENCE_ITEM')).toContainText('2026-05-02');
  await close(page);
  await packetOf(page, /\bSn2( ?[,、]|$)/, 'Sn2');
  await expect(dialog(page).locator('[data-testid="packet-precheck"][data-result="candidate"]')).toHaveCount(2);
  await expect(dialog(page).getByTestId('packet-prechecks')).toContainText('Missing: owner, version, status, date, location');
  // Every pre-check runs, EV.10's included (#1397, L3): none is not run.
  await expect(dialog(page).locator('[data-testid="packet-precheck"][data-result="not_run"]')).toHaveCount(0);
});

test('Copy as JSON copies the packet as built, with what to look at', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Reading the clipboard back is Chromium’s alone.');
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await opened(page);
  await packetOf(page, /\bG2( ?[,、]|$)/, 'G2');
  await dialog(page).getByTestId('packet-intent').fill('Wet roads?');
  await page.getByTestId('packet-copy').click();
  await expect(page.getByTestId('packet-copied')).toHaveText('Copied.');
  const copied = JSON.parse(await page.evaluate(() => navigator.clipboard.readText())) as {
    element: { element_id: string };
    profile: { id: string };
    data_packages: { id: string; state: string; data: Record<string, unknown> | null }[];
  };
  expect(copied.element.element_id).toBe('G2');
  expect(copied.profile.id).toBe('claim_review');
  const intent = copied.data_packages.find((each) => each.id === 'USER_REVIEW_INTENT');
  expect(intent?.data?.review_intent).toBe('Wet roads?');
  const children = copied.data_packages.find((each) => each.id === 'CHILDREN');
  // CG1 challenges G2 and is no child of it (SCCG 0.12.1, V22): its own
  // packet gives G2 as its PARENT.
  expect(children?.data?.relationship_types).toEqual(['SupportedBy']);
  // The dialog shows the intent once applied.
  await expect(pkg(page, 'USER_REVIEW_INTENT')).toContainText('Wet roads?');
});

test('a pass marked as having found nothing; a finding filed in it takes the mark away', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await expect(standing(page, 'wording')).toHaveText('Not reviewed');
  await page.getByTestId('element-review-packet').click();
  await packetPass(page, 'wording').getByTestId('packet-mark').click();
  await expect(packetPass(page, 'wording').getByTestId('packet-pass-standing')).toHaveText('Nothing found');
  await expect(page.getByTestId('status')).toHaveText('Wording of Goal G2: nothing found.');
  await close(page);
  await expect(standing(page, 'wording')).toHaveText('Nothing found');
  await expect(standing(page, 'structure')).toHaveText('Not reviewed');
  // A finding in the wording pass: the mark goes, and the status says so.
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Mitigated how far?');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('status')).toHaveText('Wording of Goal G2: mark removed, a finding is open.');
  await expect(standing(page, 'wording')).toHaveText('1 open finding');
  // While it is open, the pass cannot be marked.
  await page.getByTestId('element-review-packet').click();
  await expect(packetPass(page, 'wording').getByTestId('packet-mark')).toHaveCount(0);
  // Another pass is marked, then the mark removed.
  await packetPass(page, 'structure').getByTestId('packet-mark').click();
  await expect(packetPass(page, 'structure').getByTestId('packet-pass-standing')).toHaveText('Nothing found');
  await packetPass(page, 'structure').getByTestId('packet-unmark').click();
  await expect(packetPass(page, 'structure').getByTestId('packet-pass-standing')).toHaveText('Not reviewed');
  await expect(page.getByTestId('status')).toHaveText('Structure of Goal G2 is no longer marked.');
});

test('a pass is marked from its row in Element Properties, with no packet, and its mark removed there (#1305)', async ({ page }) => {
  // Development mode off: the packet is not offered, the passes' controls are.
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await expect(page.getByTestId('element-review-packet')).toHaveCount(0);
  await expect(page.getByTestId('element-review-pass-mark')).toHaveCount(4);
  // What the pass covers, behind its (?), in the catalogue's English.
  const about = pass(page, 'wording').getByTestId('element-review-pass-about');
  await about.getByRole('button', { name: 'About Wording' }).click();
  await expect(await toggletipSaid(about)).toContainText('Is the claim stated well');
  await page.keyboard.press('Escape');
  await pass(page, 'wording').getByRole('button', { name: 'Mark nothing found: Wording' }).click();
  await expect(standing(page, 'wording')).toHaveText('Nothing found');
  await expect(page.getByTestId('status')).toHaveText('Wording of Goal G2: nothing found.');
  // The focus goes to the command in its place.
  await expect(pass(page, 'wording').getByRole('button', { name: 'Remove mark: Wording' })).toBeFocused();
  await expect(standing(page, 'structure')).toHaveText('Not reviewed');
  // A finding in the pass takes the mark away, and the pass offers no mark while it is open.
  await page.getByTestId('element-review-file').click();
  await page.getByRole('dialog').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('Mitigated how far?');
  await page.getByTestId('finding-file').click();
  await expect(standing(page, 'wording')).toHaveText('1 open finding');
  await expect(pass(page, 'wording').getByRole('button')).toHaveCount(1); // its (?) alone
  // Another pass marked, then its mark removed, by the keyboard.
  await pass(page, 'structure').getByRole('button', { name: 'Mark nothing found: Structure' }).click();
  await expect(standing(page, 'structure')).toHaveText('Nothing found');
  await page.keyboard.press('Enter');
  await expect(standing(page, 'structure')).toHaveText('Not reviewed');
  await expect(page.getByTestId('status')).toHaveText('Structure of Goal G2 is no longer marked.');
  await expect(pass(page, 'structure').getByRole('button', { name: 'Mark nothing found: Structure' })).toBeFocused();
});

test('what the packet is, behind a (?) by its title; its marks wait, saying why, while a proposal is previewed (DPk1, DPk2)', async ({ page }) => {
  await opened(page);
  await select(page, /\bG1( ?[,、]|$)/, 'G1');
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByTestId('element-review-packet').click();
  await expect(page.getByRole('dialog')).toHaveAccessibleName('Review packet of Goal G1');
  const about = page.getByRole('dialog').getByTestId('packet-tip');
  await about.getByRole('button', { name: 'About the review packet' }).click();
  await expect(await toggletipSaid(about)).toHaveText('What SCCG gives a reviewer of this node.');
  await page.keyboard.press('Escape');
  await expect(dialog(page)).toBeVisible();
  // There, unavailable, and why when tried: no sentence under the passes.
  const mark = packetPass(page, 'wording').getByTestId('packet-mark');
  await expect(mark).toHaveAttribute('aria-disabled', 'true');
  await expect(mark).toHaveAccessibleDescription('Not while a proposal is previewed.');
  await mark.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: 'Not while a proposal is previewed.' })).toBeVisible();
  await expect(packetPass(page, 'wording').getByTestId('packet-pass-standing')).toHaveText('Not reviewed');
});

test('a mark is stale when its node changes; a profile without passes is marked whole', async ({ page }) => {
  await opened(page);
  await packetOf(page, /\bSn1( ?[,、]|$)/, 'Sn1');
  await expect(dialog(page).getByTestId('packet-pass')).toHaveCount(1);
  await expect(dialog(page).getByTestId('packet-pass')).toContainText('The whole profile');
  await dialog(page).getByTestId('packet-mark').click();
  await close(page);
  await expect(page.getByTestId('element-review-pass-standing')).toHaveText('Nothing found');
  await page.getByTestId('element-statement').fill('Validation report VR-04, section 6.4.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('element-review-pass-standing')).toHaveText('Nothing found (node changed since)');
  // Marked again, against the node as it is now.
  await page.getByTestId('element-review-packet').click();
  await dialog(page).getByTestId('packet-remark').click();
  await expect(dialog(page).getByTestId('packet-pass-standing')).toHaveText('Nothing found');
  await expect(dialog(page).getByTestId('packet-remark')).toHaveCount(0);
});

test('the closing question and the recovery copy count marks', async ({ page, context }) => {
  await opened(page);
  await packetOf(page, /\bG1( ?[,、]|$)/, 'G1');
  await packetPass(page, 'wording').getByTestId('packet-mark').click();
  await expect(packetPass(page, 'wording').getByTestId('packet-pass-standing')).toHaveText('Nothing found');
  await close(page);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  const asking = page.getByRole('alertdialog');
  await expect(asking.getByTestId('losing-text')).toHaveText('1 check is not saved.');
  await asking.getByRole('button', { name: 'Cancel' }).click();
  // A crash instead: the copy offers the mark back.
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await crash(page);
  const again = await context.newPage();
  await opened(again);
  await expect(again.getByTestId('recovery-also')).toHaveText('Also 1 check.');
  await again.getByTestId('recovery-restore').click();
  await select(again, /\bG1( ?[,、]|$)/, 'G1');
  await expect(standing(again, 'wording')).toHaveText('Nothing found');
});

test('in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await packetOf(page, /\bG4( ?[,、]|$)/, 'G4');
  await expect(page.getByRole('dialog')).toContainText('ゴール G4 のレビューパケット');
  await expect(pkg(page, 'SELECTED_CLAIM')).toContainText('各センサーは 80 m 以内の停止車両を検知する。');
  await expect(pkg(page, 'PARENT')).toHaveAttribute('data-state', 'available');
  await expect(pkg(page, 'INHERITED_CONTEXT').getByTestId('packet-package-state')).toHaveText('提供あり');
  await packetPass(page, 'wording').getByTestId('packet-mark').click();
  await expect(packetPass(page, 'wording').getByTestId('packet-pass-standing')).toHaveText('指摘なし');
  await close(page);
  await expect(standing(page, 'wording')).toHaveText('指摘なし');
});

test('the history shows a proposal’s commands whole, and nodes by identifier', async ({ page }) => {
  await opened(page);
  await select(page, /\bG2( ?[,、]|$)/, 'G2');
  await page.getByTestId('element-review-propose').click();
  await page.getByTestId('element-statement').fill('Unintended braking is prevented.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await page.getByTestId('element-review-packet').click();
  const history = pkg(page, 'CHANGE_HISTORY');
  await expect(history).toHaveAttribute('data-state', 'available');
  await expect(history).toContainText('setText');
  await expect(history).toContainText('Unintended braking is prevented.');
  await expect(history).not.toContainText('[object Object]');
});

test('an away element in a packet says what it repeats and in which module', async ({ page }) => {
  // Modular plan M6: the core types an away element as what it repeats and
  // marks it away; the dialog says so, in the interface's language.
  for (const [lang, goal, said, through] of [
    [
      'en',
      'away: repeats BG1, in module Braking',
      'away: repeats BSn1, in module Braking',
      'away: repeats BSn1, in module BrakingInterface',
    ],
    [
      'ja',
      '外部要素: モジュール Braking の BG1 を繰り返す',
      '外部要素: モジュール Braking の BSn1 を繰り返す',
      '外部要素: モジュール BrakingInterface の BSn1 を繰り返す',
    ],
  ] as const) {
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.addInitScript(() => localStorage.setItem('assurance-forge.development.v1', 'true'));
    await page.goto(`/?sample=modular.sacm.xmi&lang=${lang}`);
    await expect.poll(async () => (await hook(page))?.revision).toBe(1);
    await packetOf(page, /VehicleSafe/, 'G1');
    const evidence = pkg(page, 'EVIDENCE_PATH');
    // The path goes through the away goal to the goal it cites (V27), and
    // reaches the evidence two away solutions repeat.
    // The cited elements are of another module, not drawn here: the dialog
    // names them by id, as it names every element it cannot find a row for.
    await expect(evidence.getByTestId('packet-away')).toHaveCount(3);
    for (const mark of [goal, said, through]) {
      await expect(evidence.getByTestId('packet-away').filter({ hasText: `(${mark})` })).toHaveCount(1);
    }
    // A node of the case's own is not marked.
    await expect(pkg(page, 'SELECTED_CLAIM').getByTestId('packet-away')).toHaveCount(0);
    await close(page);
  }
});

test('a packet lists the challenges of its node and of its lines, and where each stands (#2006)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(() => localStorage.setItem('assurance-forge.development.v1', 'true'));
  await page.goto('/?sample=defeat.sacm.xmi&lang=en');
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await packetOf(page, /AbsSafe/, 'G6');
  const challenges = pkg(page, 'CHALLENGES');
  await expect(challenges).toHaveAttribute('data-state', 'available');
  // One against the line to its evidence, which stands and defeats it.
  const line = challenges.getByRole('listitem').filter({ hasText: 'The trials covered dry roads only.' });
  await expect(line).toContainText('to_id: Sn1');
  await expect(line).toContainText('resolution: sustained');
  // One against the goal itself, defeated in its turn.
  const own = challenges.getByRole('listitem').filter({ hasText: 'The wheels lock on ice.' });
  await expect(own).not.toContainText('relationship');
  await expect(own).toContainText('resolution: answered');
});
