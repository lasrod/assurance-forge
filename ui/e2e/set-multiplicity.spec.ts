// Setting multiplicity and optionality (W55, W56; goal G3 of the pattern
// plan): a support or context line's menu offers Multiplicity, with None,
// Many and Optional; a ball set marks the node below uninstantiated in the
// same step (PT6); a solid ball's label is typed in Element Properties. Each
// is one undo step. A node under several parents takes no ball and a node
// with a ball no second parent (PT7); its mark is not cleared (PT9).

import { expect, test, type Page } from '@playwright/test';

const CORE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const menu = (page: Page) => page.getByRole('menu').first();
const revision = async (page: Page) => (await hook(page)).revision;

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${CORE}${query}`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function openedFile(page: Page, text: string) {
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'pattern.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
}

/** The middle of the last segment of the line `relationship` draws into `to`, in page coordinates. */
async function onLine(page: Page, relationship: string, to: string) {
  const state = await hook(page);
  const box = (await canvas(page).boundingBox())!;
  const view = state.viewport!;
  const edge = state.diagram!.diagram.edges.find((candidate) => candidate.relationship === relationship && candidate.to === to)!;
  const [a, b] = edge.points.slice(-2);
  // A third of the way along: clear of the ball near the arrowhead.
  const point = { x: a.x + (b.x - a.x) / 3, y: a.y + (b.y - a.y) / 3 };
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

async function nodeCentre(page: Page, id: string) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const rect = state.diagram!.diagram.nodes.find((node) => node.id === id)!.shape.rect;
  const view = state.viewport!;
  return {
    x: box.x + (rect.x + rect.width / 2) * view.scale + view.offsetX,
    y: box.y + (rect.y + rect.height / 2) * view.scale + view.offsetY,
  };
}

async function lineMenu(page: Page, relationship: string, to: string) {
  const at = await onLine(page, relationship, to);
  await page.mouse.click(at.x, at.y, { button: 'right' });
  await expect(menu(page)).toBeVisible();
}

/** Chooses `item` from the line's Multiplicity submenu. */
async function chooseBall(page: Page, relationship: string, to: string, item: string) {
  await lineMenu(page, relationship, to);
  await menu(page).getByRole('menuitem', { name: 'Multiplicity' }).click();
  await page.getByRole('menuitemradio', { name: item }).click();
}

/** The ball the line into `to` carries, as drawn: its kind and its label. */
async function ball(page: Page, to: string) {
  const { diagram } = await hook(page);
  const edge = diagram!.diagram.edges.find((candidate) => candidate.to === to && candidate.multiplicity !== null);
  return edge?.multiplicity ? { kind: edge.multiplicity.kind, label: edge.multiplicity.label?.text ?? null } : null;
}

async function marked(page: Page, id: string) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.find((node) => node.id === id)!.decorators.some((decorator) => decorator.type === 'uninstantiated');
}

test('a solid ball is set from the line’s menu with the mark, labelled in Element Properties, and each is one undo step', async ({ page }) => {
  await opened(page);
  expect(await ball(page, 'cl_sub_2')).toBeNull();
  expect(await marked(page, 'cl_sub_2')).toBe(false);

  await chooseBall(page, 'inf_1', 'cl_sub_2', 'Many (solid ball)');
  await expect.poll(() => revision(page)).toBe(2);
  expect(await ball(page, 'cl_sub_2')).toEqual({ kind: 'many', label: null });
  // PT6: the uninstantiated mark came with it, and the status says so.
  expect(await marked(page, 'cl_sub_2')).toBe(true);
  await expect(status(page)).toHaveText('The line to cl_sub_2 has a solid ball: many. cl_sub_2 marked as uninstantiated.');

  // The submenu shows the ball the line carries.
  await lineMenu(page, 'inf_1', 'cl_sub_2');
  await menu(page).getByRole('menuitem', { name: 'Multiplicity' }).click();
  await expect(page.getByRole('menuitemradio', { name: 'Many (solid ball)' })).toBeChecked();
  await expect(page.getByRole('menuitemradio', { name: 'None' })).not.toBeChecked();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('menu')).toHaveCount(0);

  // The label, in Element Properties of the node below.
  const point = await nodeCentre(page, 'cl_sub_2');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-multiplicity')).toContainText('Many (solid ball)');
  const label = page.getByTestId('element-multiplicity-label');
  await expect(label).toHaveValue('');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect(status(page)).toHaveText('Multiplicity label changed.');
  expect(await revision(page)).toBe(3);
  expect(await ball(page, 'cl_sub_2')).toEqual({ kind: 'many', label: 'one per hazard' });

  // One undo step each: the label, then the ball with its mark.
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ball(page, 'cl_sub_2')).toEqual({ kind: 'many', label: null });
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => ball(page, 'cl_sub_2')).toBeNull();
  expect(await marked(page, 'cl_sub_2')).toBe(false);
  await page.keyboard.press('ControlOrMeta+Shift+z');
  await expect.poll(() => ball(page, 'cl_sub_2')).toEqual({ kind: 'many', label: null });
  expect(await marked(page, 'cl_sub_2')).toBe(true);
});

test('a hollow ball takes no label, None removes the ball and leaves the mark, and a context line takes one too', async ({ page }) => {
  await opened(page);
  await chooseBall(page, 'inf_1', 'cl_sub_2', 'Many (solid ball)');
  await expect.poll(() => revision(page)).toBe(2);
  const point = await nodeCentre(page, 'cl_sub_2');
  await page.mouse.click(point.x, point.y);
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect.poll(() => revision(page)).toBe(3);

  // Optional: the label goes with the solid ball, and the status says so.
  await chooseBall(page, 'inf_1', 'cl_sub_2', 'Optional (hollow ball)');
  await expect.poll(() => revision(page)).toBe(4);
  expect(await ball(page, 'cl_sub_2')).toEqual({ kind: 'optional', label: null });
  await expect(status(page)).toHaveText('The line to cl_sub_2 has a hollow ball: optional. Its label is removed.');
  // The line's menu selected the line: the node is selected again.
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-multiplicity')).toContainText('Optional (hollow ball)');
  await expect(page.getByTestId('element-multiplicity-label')).toHaveCount(0);

  // None: the ball goes, the mark stays the user's to clear.
  await chooseBall(page, 'inf_1', 'cl_sub_2', 'None');
  await expect.poll(() => revision(page)).toBe(5);
  expect(await ball(page, 'cl_sub_2')).toBeNull();
  expect(await marked(page, 'cl_sub_2')).toBe(true);
  await expect(status(page)).toHaveText('The ball on the line to cl_sub_2 is removed.');
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId('element-identifier')).toHaveValue('cl_sub_2');
  await expect(page.getByTestId('element-multiplicity')).toHaveCount(0);

  // A context line takes a ball as a support line does.
  await chooseBall(page, 'acx_1', 'ctx_1', 'Many (solid ball)');
  await expect.poll(() => revision(page)).toBe(6);
  expect(await ball(page, 'ctx_1')).toEqual({ kind: 'many', label: null });
});

test('the menu, the field and the status are worded in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await lineMenu(page, 'inf_1', 'cl_sub_2');
  await menu(page).getByRole('menuitem', { name: '多重度' }).click();
  await page.getByRole('menuitemradio', { name: '複数（黒丸）' }).click();
  await expect.poll(() => revision(page)).toBe(2);
  await expect(status(page)).toHaveText('cl_sub_2 への線に黒丸（複数）を付けました。cl_sub_2 を未具体化にしました。');
  const point = await nodeCentre(page, 'cl_sub_2');
  await page.mouse.click(point.x, point.y);
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('ハザードごとに 1 つ');
  await label.press('Enter');
  await expect.poll(() => ball(page, 'cl_sub_2')).toEqual({ kind: 'many', label: 'ハザードごとに 1 つ' });
  await expect(status(page)).toHaveText('多重度のラベルを変更しました。');
});

/**
 * `both` is under `g` and `sub`; `one` is under `g` alone, with a ball. Each
 * a pattern element, as GSN draws it.
 */
const PARENTS = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="sub"><name content="sub"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="both"><name content="both"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="one" isAbstract="true"><name content="one"/>
      <taggedValue xmi:id="t1"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="sub" target="g"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="both" target="g"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i3" source="both" target="sub"/>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i4" source="one" target="g"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;

test('a node under several parents takes no ball, and one with a ball keeps its mark and its one parent', async ({ page }) => {
  await openedFile(page, PARENTS);
  const opened = await revision(page);
  // PT7: the item says why, and offers nothing.
  await lineMenu(page, 'i2', 'both');
  const item = menu(page).getByRole('menuitem', { name: 'Multiplicity' });
  await expect(item).toHaveAttribute('aria-disabled', 'true');
  await expect(item).toHaveAccessibleDescription('This element is under several parents, so a ball could not say which line it is on.');
  await page.keyboard.press('Escape');

  // PT9: the mark the ball needs is not cleared.
  const point = await nodeCentre(page, 'one');
  await page.mouse.click(point.x, point.y, { button: 'right' });
  await menu(page).getByRole('menuitem', { name: 'Clear the uninstantiated mark' }).click();
  await expect(status(page)).toHaveText(
    'Nothing changed. The line to this element has a multiplicity ball, which needs the element uninstantiated, so the mark stays.',
  );
  // PT7: nor is it given another parent.
  await page.mouse.click(point.x, point.y, { button: 'right' });
  await menu(page).getByRole('menuitem', { name: 'Connect to another parent…' }).click();
  await expect(status(page)).toContainText('The line to this element has a multiplicity ball, which is on its one line, so it is not connected to another parent.');
  expect(await revision(page)).toBe(opened);
  expect(await marked(page, 'one')).toBe(true);
});

/** `plain` is under `g` with a solid ball another tool wrote, and no mark. */
const UNMARKED = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="plain"><name content="plain"/>
      <taggedValue xmi:id="t1"><key><value content="assuranceForge.gsn.multiplicity"/></key><content><value content="many"/></content></taggedValue>
    </argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="plain" target="g"/>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;

test('a label typed on a node with a ball and no mark marks it, and the status says so', async ({ page }) => {
  await openedFile(page, UNMARKED);
  const opened = await revision(page);
  expect(await marked(page, 'plain')).toBe(false);
  const point = await nodeCentre(page, 'plain');
  await page.mouse.click(point.x, point.y);
  const label = page.getByTestId('element-multiplicity-label');
  await label.fill('one per hazard');
  await label.press('Enter');
  await expect.poll(() => ball(page, 'plain')).toEqual({ kind: 'many', label: 'one per hazard' });
  expect(await marked(page, 'plain')).toBe(true);
  await expect(status(page)).toHaveText('Multiplicity label changed. plain marked as uninstantiated.');
  // One step: undo takes the label and the mark back together.
  await canvas(page).focus();
  await page.keyboard.press('Control+z');
  await expect.poll(() => ball(page, 'plain')).toEqual({ kind: 'many', label: null });
  expect(await marked(page, 'plain')).toBe(false);
  expect(await revision(page)).toBe(opened + 2);
});

test('choosing the ball a line already carries adds the mark it lacks', async ({ page }) => {
  await openedFile(page, UNMARKED);
  const opened = await revision(page);
  await chooseBall(page, 'i1', 'plain', 'Many (solid ball)');
  await expect.poll(() => marked(page, 'plain')).toBe(true);
  await expect(status(page)).toHaveText('The line to plain has a solid ball: many. plain marked as uninstantiated.');
  expect(await revision(page)).toBe(opened + 1);
});
