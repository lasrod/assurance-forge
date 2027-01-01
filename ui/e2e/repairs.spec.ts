// The repairs a problem offers (milestone 2, step 8, G2; F1 and F4): a
// cycle offers each of its lines, a stale undeveloped mark is cleared, and a
// problem whose repairs cannot be made here says why when Repair is tried.
// Each repair is the edit it names, one undo step; one alone is a button
// that names it, several a Repair menu, with no sentence beside either (R8
// and PP1 to PP4 of docs/roadmap/ui-text.md).

import { expect, test, type Page } from '@playwright/test';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const status = (page: Page) => page.getByTestId('status');
const rows = (page: Page) => page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
const offered = (page: Page) => page.getByTestId('problem-repair');

async function opened(page: Page, sample: string, query = '') {
  await page.goto(`/?sample=${sample}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  // The status bar's counts open the panel.
  await page.getByTestId('problem-counts').click();
}

test('a cycle offers each of its lines, and one removed breaks it', async ({ page }) => {
  await opened(page, 'gallery-roots-and-cycle.sacm.xmi');
  const cycles = rows(page).filter({ hasText: 'AF-GSN-001' });
  await expect(cycles).toHaveCount(2);
  // Ca, Cb and Cc support each other in a circle: one row, and a menu of
  // its lines.
  await cycles.first().click();
  // A menu button alone: no sentence beside it.
  await expect(offered(page)).toHaveText('Repair', { useInnerText: true });
  await expect(offered(page).getByRole('button')).toHaveText('Repair');
  await offered(page).getByRole('button', { name: 'Repair' }).click();
  const menu = page.getByRole('menu');
  await expect(menu.getByRole('menuitem')).toHaveText([
    'Remove the line from Ca to Cb',
    'Remove the line from Cb to Cc',
    'Remove the line from Cc to Ca',
  ]);
  // The list stays in view.
  await expect(cycles.first()).toBeInViewport();
  await menu.getByRole('menuitem', { name: 'Remove the line from Cb to Cc' }).click();

  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(status(page)).toHaveText('Line from Cb to Cc removed.');
  await expect(cycles).toHaveCount(1);

  await page.keyboard.press('ControlOrMeta+z');
  await expect(cycles).toHaveCount(2);
});

test('a stale undeveloped mark is cleared from its problem', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  await rows(page).filter({ hasText: 'AF-GSN-010' }).click();
  await expect(offered(page).getByRole('button')).toHaveText('Clear the undeveloped mark of cl_sub_2');
  await offered(page).getByRole('button').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(rows(page).filter({ hasText: 'AF-GSN-010' })).toHaveCount(0);
});

test('a problem whose repair cannot be made here says why', async ({ page }) => {
  // The Goal g is given as context of h (AF-GSN-005), and that line is
  // challenged by k: it is not removed alone.
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="g"><name content="g"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="h"><name content="h"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="k"><name content="k"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedContext" xmi:id="x" source="g" target="h"><name content="x"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="ch" source="k" target="x" isCounter="true"><name content="ch"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'challenged.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xml) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await page.getByTestId('problem-counts').click();
  await rows(page).filter({ hasText: 'AF-GSN-005' }).click();
  await expect(offered(page)).toHaveCount(0);
  // Repair is there, unavailable: no sentence stands, and it says why when tried (PP4).
  const refused = page.getByTestId('problem-repair-refused');
  // What is seen: its reason is its description, read and not shown.
  await expect
    .poll(() =>
      refused.evaluate((element) => {
        const seen = element.cloneNode(true) as HTMLElement;
        seen.querySelectorAll('.datum-visually-hidden').forEach((hidden) => hidden.remove());
        return seen.textContent?.trim();
      }),
    )
    .toBe('Repair');
  const repair = refused.getByRole('button', { name: 'Repair' });
  await expect(repair).toHaveAttribute('aria-disabled', 'true');
  const why = 'This line is challenged, so it is not removed on its own. Remove or move the challenge first.';
  await expect(repair).toHaveAccessibleDescription(why);
  await repair.click({ force: true });
  await expect(page.locator('.datum-tooltip').filter({ hasText: why })).toBeVisible();
  expect((await hook(page))?.revision).toBe(1);
});

test('the repairs are worded in Japanese', async ({ page }) => {
  await opened(page, 'gallery-roots-and-cycle.sacm.xmi', '&lang=ja');
  // The list is named in Japanese too.
  await page.getByRole('option').filter({ hasText: 'AF-GSN-001' }).first().click();
  await expect(offered(page)).toHaveText('修復', { useInnerText: true });
  await offered(page).getByRole('button', { name: '修復' }).click();
  await expect(page.getByRole('menu').getByRole('menuitem').first()).toHaveText('Ca から Cb への線を削除');
});

test('a shared identifier is renumbered from its problem, and Undo takes it back', async ({ page }) => {
  // a and b are both G1, and b is drawn under a.
  const tagged = (id: string) =>
    `<argumentElement xmi:type="sacm:Claim" xmi:id="${id}"><name content="${id}"/><taggedValue xmi:id="t${id}"><key><value content="assuranceForge.gsn.identifier"/></key><content><value content="G1"/></content></taggedValue></argumentElement>`;
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    ${tagged('a')}${tagged('b')}
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i" source="b" target="a"><name content="i"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles({ name: 'shared.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xml) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await page.getByTestId('problem-counts').click();
  const shared = rows(page).filter({ hasText: 'AF-GSN-009' });
  await shared.click();
  await expect(offered(page).getByRole('button')).toHaveText('Keep G1 on the first, renumber the others: b as G2');
  // Drawn as one sentence, the name it quotes not laid out apart (#1190).
  expect(await offered(page).getByRole('button').evaluate((button) => (button as HTMLElement).innerText)).toBe('Keep G1 on the first, renumber the others: b as G2');
  await offered(page).getByRole('button').click();

  await expect(status(page)).toHaveText('Renumbered as G2.');
  await expect(shared).toHaveCount(0);
  const identifiers = (await hook(page)).diagram!.diagram.nodes.map((node) => node.text.find((line) => line.role === 'identifier')?.text);
  expect(identifiers.sort()).toEqual(['G1', 'G2']);

  await page.keyboard.press('ControlOrMeta+z');
  await expect(shared).toHaveCount(1);
});

/** A case where the Strategy s is at an end: s supports g, and g2 supports s; with `more`. */
function strategyAtEnd(more = '') {
  const claim = (id: string) => `<argumentElement xmi:type="sacm:Claim" xmi:id="${id}"><name content="${id}"/></argumentElement>`;
  return `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    ${claim('g')}${claim('g2')}${claim('h')}
    <argumentElement xmi:type="sacm:ArgumentReasoning" xmi:id="s"><name content="s"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="up" source="s" target="g"><name content="up"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="down" source="g2" target="s"><name content="down"/></argumentElement>
    ${more}
  </argumentPackage>
</sacm:AssuranceCasePackage>`;
}

async function openXml(page: Page, xml: string, query = '') {
  await page.goto(`/${query}`);
  await page.getByTestId('open-file').setInputFiles({ name: 'strategy.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(xml) });
  await expect.poll(async () => (await hook(page))?.viewport?.scale ?? null).not.toBeNull();
  await page.getByTestId('problem-counts').click();
}

test('a Strategy at an end is made the reasoning between its Goals, and Undo takes it back', async ({ page }) => {
  await openXml(page, strategyAtEnd());
  const atEnd = rows(page).filter({ hasText: 'AF-GSN-007' });
  await expect(atEnd).toHaveCount(2);
  await atEnd.first().click();
  await expect(offered(page).getByRole('button')).toHaveText('Make s the reasoning under g');
  await offered(page).getByRole('button').click();

  await expect(status(page)).toHaveText('s is now the reasoning under g.');
  await expect(atEnd).toHaveCount(0);
  const lines = (await hook(page)).diagram!.diagram.edges.map((edge) => `${edge.from}>${edge.to}`).sort();
  expect(lines).toEqual(['g>s', 's>g2']);
  expect((await hook(page)).selected).toBe('s');

  await page.keyboard.press('ControlOrMeta+z');
  await expect(atEnd).toHaveCount(2);
});

test('a Strategy that supports two Goals says why it is not made the reasoning', async ({ page }) => {
  await openXml(
    page,
    strategyAtEnd('<argumentElement xmi:type="sacm:AssertedInference" xmi:id="up2" source="s" target="h"><name content="up2"/></argumentElement>'),
  );
  await rows(page).filter({ hasText: 'AF-GSN-007' }).first().click();
  await expect(offered(page)).toHaveCount(0);
  await expect(page.getByTestId('problem-repair-refused').getByRole('button', { name: 'Repair' })).toHaveAccessibleDescription(
    'This Strategy supports no Goal, several, or one together with something else, so it cannot become the reasoning of one line above.',
  );
});

test('making a Strategy the reasoning is worded in Japanese', async ({ page }) => {
  await openXml(page, strategyAtEnd(), '?lang=ja');
  await page.getByRole('option').filter({ hasText: 'AF-GSN-007' }).first().click();
  await expect(offered(page).getByRole('button')).toHaveText('s を g の下の推論にする');
  await offered(page).getByRole('button').click();
  await expect(status(page)).toHaveText('s を g の下の推論にしました。');
});

test('a repair that takes an ACP with its line is made at once, said, and Undo offers it again', async ({ page }) => {
  // a and b support each other; the line from a to b carries ACP1's description.
  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<sacm:AssuranceCasePackage xmlns:sacm="http://www.omg.org/spec/SACM/20220301" xmlns:xmi="http://www.omg.org/spec/XMI/20131001" xmi:id="case">
  <name content="Case"/>
  <argumentPackage xmi:id="p"><name content="P"/>
    <argumentElement xmi:type="sacm:Claim" xmi:id="a"><name content="a"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="b"><name content="b"/></argumentElement>
    <argumentElement xmi:type="sacm:Claim" xmi:id="ACP1"><name content="ACP1"/><taggedValue xmi:id="tv"><key><value content="assuranceForge.gsn.acp"/></key><content><value content="description"/></content></taggedValue></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i1" source="b" target="a" metaClaim="ACP1"><name content="i1"/></argumentElement>
    <argumentElement xmi:type="sacm:AssertedInference" xmi:id="i2" source="a" target="b"><name content="i2"/></argumentElement>
  </argumentPackage>
</sacm:AssuranceCasePackage>`;
  await openXml(page, xml);
  await rows(page).filter({ hasText: 'AF-GSN-001' }).click();
  const trigger = offered(page).getByRole('button', { name: 'Repair' });
  await trigger.click();
  await page.getByRole('menu').getByRole('menuitem', { name: 'Remove the line from a to b' }).click();
  // The ACP goes with the line: nothing asked (R4), and said with Undo.
  await expect(status(page)).toHaveText('Line from a to b removed, with ACP1.');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await page.getByTestId('status-undo').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await rows(page).filter({ hasText: 'AF-GSN-001' }).click();
  await expect(trigger).toBeEnabled();
  await trigger.click();
  await expect(page.getByRole('menu').getByRole('menuitem')).toHaveCount(2);
});

test('a resource nothing cites is removed from its problem, and undo brings it back (W52)', async ({ page }) => {
  await opened(page, 'problems-registers.sacm.xmi');
  const old = rows(page).filter({ hasText: 'Nothing in this file cites the resource “Old report”.' });
  await old.click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the resource');
  await offered(page).getByRole('button').click();

  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(status(page)).toHaveText('Resource “Old report” removed. Another file that cites it by reference now names nothing.');
  await expect(old).toHaveCount(0);
  // The other one nothing cites stays, and still offers its removal.
  const unnamed = rows(page).filter({ hasText: 'Nothing in this file cites an unnamed resource (RES_unnamed).' });
  await expect(unnamed).toHaveCount(1);

  await page.keyboard.press('ControlOrMeta+z');
  await expect(old).toHaveCount(1);
});

test('a resource nothing cites is removed in Japanese too', async ({ page }) => {
  await opened(page, 'problems-registers.sacm.xmi', '&lang=ja');
  const unnamed = page.getByRole('listbox', { name: '問題' }).getByRole('option').filter({ hasText: 'このファイルには名前のないリソース（RES_unnamed）を引用しているものがありません。' });
  await unnamed.click();
  await expect(offered(page).getByRole('button')).toHaveText('リソースを削除');
  await offered(page).getByRole('button').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(status(page)).toHaveText('リソースを削除しました。参照でこれを引用している他のファイルは、何も指さなくなります。');
  await expect(unnamed).toHaveCount(0);
});

test('a Solution removed leaves its artifact, which its problem removes, and undo brings it back (W103, #1380)', async ({ page }) => {
  // A file linked with no other (W103): evidence.sacm.xmi cites another file, so none of its artifacts is shown unused.
  await opened(page, 'review-packets.sacm.xmi');
  const audit = rows(page).filter({ hasText: 'Nothing in this file cites the artifact “Sensor test report”.' });
  await expect(audit).toHaveCount(0);
  // Sn2, the only evidence citing the report, removed: the report stays.
  // All of it in view, so each node can be clicked.
  await page.getByRole('button', { name: 'Fit to view' }).click();
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'Sn2')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe('Sn2');
  await page.locator('.af-canvas-host').focus();
  await page.keyboard.press('Delete');
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  await expect(audit).toHaveCount(1);

  // Chosen, it selects nothing the diagram draws, and offers its removal.
  await audit.click();
  await expect(offered(page).getByRole('button')).toHaveText('Remove the artifact');
  await offered(page).getByRole('button').click();
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  // What another file citing it by reference is left with, said with what was done.
  await expect(status(page)).toHaveText('Artifact “Sensor test report” removed. Another file that cites it by reference now names nothing.');
  await expect(audit).toHaveCount(0);

  await page.keyboard.press('ControlOrMeta+z');
  await expect(audit).toHaveCount(1);
});
