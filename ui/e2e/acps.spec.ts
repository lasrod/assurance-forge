// Assurance claim points (milestone 2, step 7): a line's menu adds one with a
// description, with a goal in the line's own module (A9), or with a
// confidence argument in a package of its own; a click on one shows its
// argument; a line's menu also links one to the top goal of a package, the
// line's own among them; a Solution or a Context says why not yet.

import { readFileSync } from 'node:fs';

import { expect, test, type Page } from '@playwright/test';
import { consequence } from './patterns';
import { wholeCase } from './wholeCase';

const SAMPLE = 'acps.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const explorer = (page: Page) => page.getByRole('tree', { name: 'Case Explorer' });

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // A case of several modules opens on them (#1304): these tests work in the whole case.
  await wholeCase(page, { ifModules: true });
}

const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;

async function toPage(page: Page, point: { x: number; y: number }) {
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

/** The middle of the first segment of the line `relationship` draws into `to`. */
async function onLine(page: Page, relationship: string, to: string) {
  const edge = (await hook(page)).diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points;
  // A third of the way, clear of an ACP's square at its middle.
  return toPage(page, { x: a.x + (b.x - a.x) / 3, y: a.y + (b.y - a.y) / 3 });
}

/** The centre of the ACP of `claim`'s square. */
async function onAcp(page: Page, claim: string) {
  const edges = (await hook(page)).diagram!.diagram.edges;
  const acp = edges.flatMap((edge) => edge.acps).find((candidate) => candidate.claim === claim)!;
  return toPage(page, { x: acp.square.x + acp.square.width / 2, y: acp.square.y + acp.square.height / 2 });
}

const acpsOn = async (page: Page, relationship: string) =>
  (await hook(page)).diagram!.diagram.edges.find((edge) => edge.relationship === relationship)!.acps.map((acp) => acp.label.text);

test('a line takes an ACP with a description, whose text is ready to type, and Undo takes it back', async ({ page }) => {
  await opened(page);
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu', { name: 'Line' });
  await expect(menu.getByRole('menuitem')).toHaveText([
    'Add Counter Goal',
    'Add Counter Evidence',
    // Defeat follows a challenge (DF6): unavailable, nothing challenges it, its reason inside it.
    /^Mark Defeated/,
    'Add ACP with Description',
    'Add ACP with Goal in This Module',
    'Add ACP with Confidence Argument',
    // The top goals of the packages: ACP4 of the line's own, ACP2 of another.
    'Link ACP to',
    // No ball to remove, and none is set in a case (W65).
    /^Remove Line/,
  ]);
  await menu.getByRole('menuitem', { name: 'Add ACP with Description' }).click();

  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(status(page)).toHaveText('ACP5 added.');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP5']);
  // Not a node: its text is the ACP's, ready to type.
  const description = page.getByTestId('element-statement');
  await expect(description).toBeFocused();
  await page.keyboard.type('The test rig was calibrated before each run.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  // The description stays selected: its text is kept in view.
  const claim = (await hook(page)).selected;
  expect(claim).not.toBeNull();
  await expect(description).toHaveValue('The test rig was calibrated before each run.');

  await page.keyboard.press('ControlOrMeta+z');
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => (await hook(page))?.revision).toBe(5);
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual([]);
});

test('a confidence argument is a package of its own, shown with its goal named', async ({ page }) => {
  await opened(page);
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu', { name: 'Line' }).getByRole('menuitem', { name: 'Add ACP with Confidence Argument' }).click();

  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect.poll(() => shown(page)).not.toBeNull();
  await expect(explorer(page).getByRole('treeitem', { name: /Confidence ACP5/ })).toHaveAttribute('aria-selected', 'true');
  const goal = (await hook(page)).diagram!.diagram.nodes;
  expect(goal).toHaveLength(1);
  await expect.poll(async () => (await hook(page)).selected).toBe(goal[0].id);
  await expect(page.getByTestId('element-name')).toBeFocused();

  // The whole case labels the ACP with the package.
  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP5[Confidence ACP5]']);
});

for (const [row, claim, label] of [['S1', 'ACP1', 'ACP1'], ['Sn1', 'ACP2', 'ACP2[Confidence]']] as const) {
  test(`the keyboard opens ${claim} from its line without editing the case`, async ({ page }) => {
    await opened(page);
    await page.locator('.af-canvas-host').focus();
    await page.keyboard.press('Home');
    for (let step = 0; step < 20 && (await hook(page)).active !== row; step += 1) await page.keyboard.press('ArrowDown');
    expect((await hook(page)).active).toBe(row);
    await page.keyboard.press('Alt+ArrowUp');
    await page.keyboard.press('Shift+F10');
    const line = page.getByRole('menu', { name: 'Line' });
    await expect(line.getByRole('menuitem', { name: `Remove ${label}`, exact: true })).toBeVisible();
    const show = line.getByRole('menuitem', { name: `Show ${label}`, exact: true });
    await expect(show).toBeVisible();
    for (let step = 0; step < 20 && !(await show.evaluate((item) => item === document.activeElement)); step += 1) await page.keyboard.press('ArrowDown');
    await expect(show).toBeFocused();
    await page.keyboard.press('Enter');
    await expect.poll(async () => (await hook(page)).selected).toBe(claim);
    if (claim === 'ACP1') await expect(page.getByTestId('element-statement')).toHaveValue(/HAZOP of the final design/);
    else await expect.poll(() => shown(page)).toBe('argpkg_confidence');
    expect((await hook(page)).revision).toBe(1);
  });
}

test('a read-only line offers only to show its ACP, also in Japanese', async ({ page }) => {
  // A Goal declared by its GSN Metamodel class makes the file read-only (GF-1).
  const text = readFileSync(`../testdata/sacm/${SAMPLE}`, 'utf8')
    .replace('xmlns:sacm=', 'xmlns:gsn_="http://scsc.acwg.gsn/2.0" xmlns:sacm=')
    .replace('xmi:type="sacm:Claim" xmi:id="G1"', 'xmi:type="gsn_:Goal" xmi:id="G1"');
  await page.route(`**/samples/${SAMPLE}`, (route) => route.fulfill({ status: 200, contentType: 'application/xml', body: text }));
  await opened(page, '&lang=ja');
  const at = await onAcp(page, 'ACP1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const items = page.getByRole('menu').getByRole('menuitem');
  await expect(items).toHaveText(['ACP1 を表示']);
  await items.click();
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  expect((await hook(page)).revision).toBe(1);
});

test('a click on an ACP shows its confidence argument, or its description', async ({ page }) => {
  await opened(page);
  const elsewhere = await onAcp(page, 'ACP2');
  await page.mouse.click(elsewhere.x, elsewhere.y);
  await expect.poll(() => shown(page)).toBe('argpkg_confidence');
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP2');

  // The file's row shows the modules (#1304): the whole case from its menu.
  await wholeCase(page);
  await expect.poll(() => shown(page)).toBeNull();
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const described = await onAcp(page, 'ACP1');
  await page.mouse.click(described.x, described.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await expect(page.getByTestId('element-statement')).toHaveValue(/HAZOP of the final design/);
  // Named as what it is: not a Goal, and with no undeveloped mark.
  await expect(page.getByText('ACP description')).toBeVisible();
  await expect(page.getByTestId('element-support')).toHaveCount(0);
  // Reviewed as the justification it is (V14, #1397).
  await expect(page.getByTestId('element-sccg-profile')).toHaveText('Justification review');
});

test('a finding is filed on an ACP’s description, and its row in the Problems list goes back to it', async ({ page }) => {
  await opened(page);
  const described = await onAcp(page, 'ACP1');
  await page.mouse.click(described.x, described.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  // From the Review menu, as from Element Properties: the description is what is selected.
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'New finding…' }).click();
  const filing = page.getByRole('dialog', { name: 'File a finding on ACP1' });
  await expect(filing).toBeVisible();
  // DATUM's label covers the whole row and takes the press.
  await filing.getByRole('radio', { name: /^SU\.3/ }).check({ force: true });
  await filing.getByTestId('finding-problem').fill('The study is named, not cited.');
  await filing.getByTestId('finding-file').click();
  await expect(filing).toBeHidden();
  await expect(page.getByTestId('element-review-findings')).toContainText('The study is named, not cited.');

  // Away and back by the finding's row.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /G1/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBe('ACP1');
  await page.getByTestId('problem-counts').click();
  const row = page.getByRole('listbox', { name: 'Problems' }).getByRole('option').filter({ hasText: 'Finding F1 on ACP1' });
  await row.click();
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');

  // Its warning mark, beside the square on the side its label is not (#1595): says what is wrong, and chooses it.
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /G1/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBe('ACP1');
  const square = await onAcp(page, 'ACP1');
  const { scale } = (await hook(page)).viewport!;
  const mark = { x: square.x - 5 * scale - 10, y: square.y };
  await page.mouse.move(mark.x, mark.y);
  await expect(page.getByTestId('problem-mark-tip')).toContainText('The study is named, not cited.');
  await page.mouse.click(mark.x, mark.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await expect(page.getByRole('listbox', { name: 'Problems' }).getByRole('option', { selected: true })).toContainText('Finding F1 on ACP1');
});

test('a proposal that changes an ACP’s description is stepped to on the diagram (#1595)', async ({ page }) => {
  await opened(page);
  const described = await onAcp(page, 'ACP1');
  await page.mouse.click(described.x, described.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  // The role is said to be one: the type is another.
  await expect(page.getByTestId('element-review')).toContainText(/SCCG role:\s*Justification/);
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toBeVisible();
  await page.getByTestId('element-statement').fill('HAZOP report 7, revision 2.');
  await page.keyboard.press('Control+Enter');
  await expect(page.getByTestId('proposal-step-next')).toBeVisible();
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /G1/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).not.toBe('ACP1');
  // Out of view, it is brought into it.
  const inView = async () => {
    const at = await onAcp(page, 'ACP1');
    const box = (await canvas(page).boundingBox())!;
    return at.x > box.x && at.x < box.x + box.width && at.y > box.y && at.y < box.y + box.height;
  };
  const box = (await canvas(page).boundingBox())!;
  await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
  await expect(async () => {
    await page.mouse.wheel(230, 170);
    expect(await inView()).toBe(false);
  }).toPass();
  await page.getByTestId('proposal-step-next').click();
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await expect.poll(inView).toBe(true);
});

test('an ACP’s description chosen in the overview is shown in the module on screen (#1595)', async ({ page }) => {
  await opened(page);
  await explorer(page).getByRole('treeitem', { name: /^MainArgument/ }).click();
  await expect.poll(() => shown(page)).toBe('argpkg_main');
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const described = await onAcp(page, 'ACP1');
  await page.mouse.click(described.x, described.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'New finding…' }).click();
  const filing = page.getByRole('dialog', { name: 'File a finding on ACP1' });
  await filing.getByRole('radio', { name: /^SU\.3/ }).check({ force: true });
  await filing.getByTestId('finding-problem').fill('The study is named, not cited.');
  await filing.getByTestId('finding-file').click();
  await expect(filing).toBeHidden();

  await page.getByRole('radio', { name: 'Overview', exact: true }).check();
  // The names said for a screen reader are the module's own: ACP2 opens another.
  const never = page.getByTestId('overview').getByText(/^Never reviewed:.*G1/);
  await expect(never).toBeAttached();
  await expect(never).not.toContainText('ACP2');
  await page.getByTestId('overview').getByRole('button', { name: /^ACP1/ }).first().click();
  await expect(page.getByTestId('overview')).toHaveCount(0);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  expect(await shown(page)).toBe('argpkg_main');
});

test('a click on the line beside an ACP selects the line', async ({ page }) => {
  await opened(page);
  const square = await onAcp(page, 'ACP2');
  // E1 runs down: 9 px below the square's centre is on the line, off the square.
  await page.mouse.click(square.x, square.y + 9);
  const edge = (await hook(page)).diagram!.diagram.edges.find((candidate) => candidate.relationship === 'E1')!;
  await expect.poll(async () => (await hook(page)).selected).toBe(`${edge.relationship} ${edge.from} ${edge.to}`);
  expect(await shown(page)).toBeNull();
});

test("a Solution's Add ACP says it comes with SACM 2.4", async ({ page }) => {
  await opened(page);
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === 'Sn1')!;
  const at = await toPage(page, { x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height / 2 });
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: 'Add ACP' }).click();
  await expect(status(page)).toHaveText(/^Nothing changed\. An ACP on a Solution or a Context comes with SACM 2\.4/);
  expect((await hook(page))?.revision).toBe(1);
});

test('the ACP items are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem', { name: '説明付きの ACP を追加' })).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: '確信論証付きの ACP を追加' })).toBeVisible();
});

test('an ACP with a description is removed from its line’s menu, or by Delete once selected, and Undo brings it back', async ({ page }) => {
  await opened(page);
  // A right-click on the ACP opens its line's menu, which removes it.
  const square = await onAcp(page, 'ACP1');
  await page.mouse.click(square.x, square.y, { button: 'right' });
  const menu = page.getByRole('menu', { name: 'Line' });
  await menu.getByRole('menuitem', { name: 'Remove ACP1' }).click();
  await expect(status(page)).toHaveText('ACP1 removed.');
  await expect.poll(async () => acpsOn(page, 'I1')).toEqual([]);
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => acpsOn(page, 'I1')).toEqual(['ACP1']);

  // A click shows its description; Delete removes the ACP with it.
  const again = await onAcp(page, 'ACP1');
  await page.mouse.click(again.x, again.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect(status(page)).toHaveText('ACP1 removed.');
  await expect.poll(async () => acpsOn(page, 'I1')).toEqual([]);
});

test('an ACP with a confidence argument is removed alone or with it, as its line’s menu offers each (R6)', async ({ page }) => {
  await opened(page);
  const confidence = explorer(page).getByRole('treeitem', { name: /^Confidence/ });
  await expect(confidence).toHaveCount(1);
  const menu = async () => {
    const at = await onLine(page, 'E1', 'Sn1');
    await page.mouse.click(at.x, at.y, { button: 'right' });
    const line = page.getByRole('menu', { name: 'Line' });
    // Two items, the second counting what the argument holds: nothing asked after.
    await expect(line.getByRole('menuitem', { name: /^Remove ACP2\[Confidence\]/ })).toHaveText(['Remove ACP2[Confidence]', 'Remove ACP2[Confidence] and its argument (2)']);
    return line;
  };

  // Alone: only the ACP goes; the package stays in the Case Explorer.
  await (await menu()).getByRole('menuitem', { name: 'Remove ACP2[Confidence]', exact: true }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] removed.');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual([]);
  await expect(confidence).toHaveCount(1);
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual(['ACP2[Confidence]']);

  // With it: the package goes too, in one undo step, which the status line offers.
  await (await menu()).getByRole('menuitem', { name: 'Remove ACP2[Confidence] and its argument (2)' }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] and its confidence argument removed.');
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual([]);
  await expect(confidence).toHaveCount(0);
  await page.getByTestId('status-undo').click();
  await expect(confidence).toHaveCount(1);
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual(['ACP2[Confidence]']);
});

test('removing an ACP is worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const at = await onLine(page, 'E1', 'Sn1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await expect(page.getByRole('menuitem', { name: 'ACP2[Confidence] を削除', exact: true })).toBeVisible();
  await page.getByRole('menuitem', { name: 'ACP2[Confidence] とその確信論証（2）を削除' }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] とその確信論証を削除しました。');
});

test('an ACP shared with another line, or tied to it, is removed alone', async ({ page }) => {
  // E2 also shows ACP1's description and ACP2's confidence argument.
  const sample = readFileSync('../testdata/sacm/acps.sacm.xmi', 'utf8');
  const shared = sample.replace('xmi:id="E2" source="Sn2" target="G3"', 'xmi:id="E2" source="Sn2" target="G3" metaClaim="ACP1 ACP2"');
  expect(shared).not.toBe(sample);
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'shared.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(shared) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP1', 'ACP2[Confidence]']);

  // Delete does not guess which line's ACP goes.
  const square = await onAcp(page, 'ACP1');
  await page.mouse.click(square.x, square.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect(status(page)).toHaveText('Nothing changed. The ACPs of several lines show this description. Remove one from its line’s menu.');
  await expect.poll(async () => acpsOn(page, 'I1')).toEqual(['ACP1']);

  // The confidence argument stays, tied to E2: only the ACP is offered (R6).
  const at = await onLine(page, 'E1', 'Sn1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const line = page.getByRole('menu', { name: 'Line' });
  await expect(line.getByRole('menuitem', { name: 'Remove ACP2[Confidence]', exact: true })).toBeVisible();
  await expect(line.getByRole('menuitem', { name: /and its argument/ })).toHaveCount(0);
  await line.getByRole('menuitem', { name: 'Remove ACP2[Confidence]', exact: true }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] removed.');
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual([]);
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP1', 'ACP2[Confidence]']);
});

test('a confidence argument kept by a removal is linked back from the line’s menu, and Undo takes it away', async ({ page }) => {
  await opened(page);
  const menu = () => page.getByRole('menu', { name: 'Line' });
  const openMenu = async () => {
    const at = await onLine(page, 'E1', 'Sn1');
    await page.mouse.click(at.x, at.y, { button: 'right' });
    await expect(menu()).toBeVisible();
  };
  // On the line, it is this line's already: not offered. ACP4, a top goal of
  // the line's own package, is (A9).
  await openMenu();
  await menu().getByRole('menuitem', { name: 'Link ACP to' }).click();
  await expect(page.getByRole('menuitem', { name: 'ACP4', exact: true })).toBeVisible();
  await expect(page.getByRole('menuitem', { name: 'ACP2[Confidence]', exact: true })).toHaveCount(0);
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(menu()).toHaveCount(0);
  await openMenu();
  await menu().getByRole('menuitem', { name: 'Remove ACP2[Confidence]', exact: true }).click();
  // Polled: the desktop's core answers after the click returns.
  await expect.poll(() => acpsOn(page, 'E1')).toEqual([]);

  // Its top goal is offered under Link ACP to, labelled as the ACP will be.
  await openMenu();
  await menu().getByRole('menuitem', { name: 'Link ACP to' }).click();
  await page.getByRole('menuitem', { name: 'ACP2[Confidence]' }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] linked.');
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual(['ACP2[Confidence]']);

  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual([]);
});

test('linking an ACP is worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menuitem', { name: 'ACP のリンク先' }).click();
  await page.getByRole('menuitem', { name: 'ACP2[Confidence]' }).click();
  await expect(status(page)).toHaveText('ACP2[Confidence] をリンクしました。');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP2[Confidence]']);
});

// ===== A goal of the local argument (A9, A10; G7) =====

/** Adds an ACP with a goal in this module to the line E2, from its menu: the goal's SACM id. */
async function localGoal(page: Page, item = 'Add ACP with Goal in This Module') {
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu').getByRole('menuitem', { name: item }).click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP5']);
  return (await hook(page)).selected!;
}

const drawn = async (page: Page, id: string) => (await hook(page)).diagram!.diagram.nodes.some((node) => node.id === id);

test('a goal in this module is a top goal beside the argument, its name ready to type, and Undo takes it back', async ({ page }) => {
  await opened(page);
  const goal = await localGoal(page);
  await expect(status(page)).toHaveText('ACP5 added.');
  // Drawn in the diagram shown, reached by no line, and labelled with no package.
  expect(await drawn(page, goal)).toBe(true);
  const edges = (await hook(page)).diagram!.diagram.edges;
  expect(edges.some((edge) => edge.to === goal)).toBe(false);
  expect(edges.find((edge) => edge.relationship === 'E2')!.acps[0].package).toBeNull();
  expect(await shown(page)).toBeNull();
  await expect(page.getByTestId('element-name')).toBeFocused();

  await page.keyboard.press('Escape');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual([]);
  await expect.poll(() => drawn(page, goal)).toBe(false);
});

test('an ACP whose goal is in this module is removed alone, or with the goal it was made with', async ({ page }) => {
  await opened(page);
  const goal = await localGoal(page);
  const menu = async () => {
    const at = await onLine(page, 'E2', 'Sn2');
    await page.mouse.click(at.x, at.y, { button: 'right' });
    const line = page.getByRole('menu', { name: 'Line' });
    await expect(line.getByRole('menuitem', { name: /^Remove ACP5/ })).toHaveText(['Remove ACP5', 'Remove ACP5 and its argument (1)']);
    return line;
  };

  // With it: the goal goes too, in one undo step.
  await (await menu()).getByRole('menuitem', { name: 'Remove ACP5 and its argument (1)' }).click();
  await expect(status(page)).toHaveText('ACP5 and its confidence argument removed.');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual([]);
  await expect.poll(() => drawn(page, goal)).toBe(false);
  await page.getByTestId('status-undo').click();
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP5']);
  await expect.poll(() => drawn(page, goal)).toBe(true);

  // Alone: the goal stays, a top goal of the module.
  await (await menu()).getByRole('menuitem', { name: 'Remove ACP5', exact: true }).click();
  await expect(status(page)).toHaveText('ACP5 removed.');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual([]);
  expect(await drawn(page, goal)).toBe(true);
});

test('removing an ACP alone names the module references that then stand for its goal, in a popup too (#1827)', async ({ page }) => {
  // Another module refers to the one the line is in, which has no interface.
  const sample = readFileSync('../testdata/sacm/acps.sacm.xmi', 'utf8');
  const referring = `<argumentPackage xmi:id="argpkg_other"><name content="Other"/><argumentElement xmi:type="sacm:ArtifactReference" xmi:id="ref_main" referencedArtifactElement="argpkg_main"/></argumentPackage></sacm:AssuranceCasePackage>`;
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'referred.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(sample.replace('</sacm:AssuranceCasePackage>', referring)) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await wholeCase(page, { ifModules: true });
  await localGoal(page);
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu', { name: 'Line' }).getByRole('menuitem', { name: 'Remove ACP5', exact: true }).click();
  const words = /^ACP5 removed\. Module references whose goals changed: .+ \(Other\)\.$/;
  await expect(status(page)).toHaveText(words);
  await expect(consequence(page)).toContainText('Module references whose goals changed');
});

test('a goal linked from the line’s own module stays when its ACP is removed', async ({ page }) => {
  await opened(page);
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu', { name: 'Line' }).getByRole('menuitem', { name: 'Link ACP to' }).click();
  // Not G1, whose argument holds the line (AF-EDIT-034).
  await expect(page.getByRole('menuitem', { name: 'G1', exact: true })).toHaveCount(0);
  await page.getByRole('menuitem', { name: 'ACP4', exact: true }).click();
  await expect(status(page)).toHaveText('ACP4 linked.');
  await expect.poll(async () => acpsOn(page, 'E2')).toEqual(['ACP4']);

  // Only the ACP is offered: the goal was not made with it (A10).
  const again = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(again.x, again.y, { button: 'right' });
  const line = page.getByRole('menu', { name: 'Line' });
  await expect(line.getByRole('menuitem', { name: 'Remove ACP4', exact: true })).toBeVisible();
  await expect(line.getByRole('menuitem', { name: /^Remove ACP4 and/ })).toHaveCount(0);
});

test('a goal in this module is worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await localGoal(page, 'このモジュールのゴール付きの ACP を追加');
  await expect(status(page)).toHaveText('ACP5 を追加しました。');
  await page.keyboard.press('Escape');
  const at = await onLine(page, 'E2', 'Sn2');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menuitem', { name: 'ACP5 とその確信論証（1）を削除' }).click();
  await expect(status(page)).toHaveText('ACP5 とその確信論証を削除しました。');
});

// ===== A circular confidence argument (#954) =====

/** Right-clicks the node `id` on the canvas, and returns its menu. */
async function nodeMenu(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  const at = await toPage(page, { x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height / 2 });
  await page.mouse.click(at.x, at.y, { button: 'right' });
  const menu = page.getByRole('menu');
  await expect(menu).toBeVisible();
  return menu;
}

test('a node is not connected or moved under the confidence argument of a line under it, which says why', async ({ page }) => {
  await opened(page);
  // ACP5 is E2's confidence argument: E2 (G3 to Sn2) is under G3.
  const goal = await localGoal(page);
  await page.keyboard.press('Escape');
  for (const item of ['Connect to another parent…', 'Move…']) {
    await (await nodeMenu(page, 'G3')).getByRole('menuitem', { name: item }).click();
    await expect(page.locator('.af-move-banner')).toBeVisible();
    // The place's menu offers nothing but giving up, and a click says why.
    await expect((await nodeMenu(page, goal)).getByRole('menuitem')).toHaveText([/^Cancel/]);
    await page.keyboard.press('Escape');
    const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === goal)!;
    const at = await toPage(page, { x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height / 2 });
    await page.mouse.click(at.x, at.y);
    await expect(status(page)).toHaveText(
      'Nothing changed. That place is in the confidence argument of a line below this element: under it, the line would be part of its own confidence argument.',
    );
    expect((await hook(page))?.revision).toBe(2);
    await page.locator('.af-move-banner').getByRole('button', { name: /^Cancel/ }).click();
    await expect(page.locator('.af-move-banner')).toBeHidden();
  }
});

// ===== Risk and confidence told apart (A11; G8) =====

/** Selects the node `id` with a click on the canvas. */
async function select(page: Page, id: string) {
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
  const at = await toPage(page, { x: node.bounds.x + node.bounds.width / 2, y: node.bounds.y + node.bounds.height / 2 });
  await page.mouse.click(at.x, at.y);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

test('a confidence argument says whose it is in Element Properties, and its module in the Case Explorer', async ({ page }) => {
  await opened(page);
  const confidence = explorer(page).getByRole('treeitem', { name: /^Confidence/ });
  await expect(confidence).toContainText('Confidence argument');
  await expect(explorer(page).getByRole('treeitem', { name: /^MainArgument/ })).not.toContainText('Confidence argument');

  // A node under ACP2's goal, and ACP4, a goal of the line's own module.
  await select(page, 'Sn3');
  await expect(page.getByTestId('element-confidence')).toHaveText('Confidence argument for ACP2[Confidence]');
  await select(page, 'ACP4');
  await expect(page.getByTestId('element-confidence')).toHaveText('Confidence argument for ACP4');
  // The risk argument says nothing.
  await select(page, 'G2');
  await expect(page.getByTestId('element-confidence')).toHaveCount(0);

  // Derived: its ACP removed, the package is an argument like any; Undo
  // makes it a confidence argument again.
  const at = await onLine(page, 'E1', 'Sn1');
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await page.getByRole('menu', { name: 'Line' }).getByRole('menuitem', { name: 'Remove ACP2[Confidence]', exact: true }).click();
  await expect.poll(async () => acpsOn(page, 'E1')).toEqual([]);
  await expect(confidence).not.toContainText('Confidence argument');
  await select(page, 'Sn3');
  await expect(page.getByTestId('element-confidence')).toHaveCount(0);
  await page.keyboard.press('ControlOrMeta+z');
  await expect(confidence).toContainText('Confidence argument');
});

test('a confidence argument is worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await expect(page.getByRole('tree', { name: 'ケースエクスプローラー' }).getByRole('treeitem', { name: /^Confidence/ })).toContainText('確信論証');
  await select(page, 'Sn3');
  await expect(page.getByTestId('element-confidence')).toHaveText('ACP2[Confidence] の確信論証');
});

test('with an ACP selected, Element has nothing to do, and closing it leaves no menu behind (#1453)', async ({ page }) => {
  await opened(page);
  const described = await onAcp(page, 'ACP1');
  await page.mouse.click(described.x, described.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('ACP1');
  await page.getByRole('menubar').getByRole('menuitem', { name: 'Element' }).click();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Nothing to do here' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);
});
