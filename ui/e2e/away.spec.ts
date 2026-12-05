// Away goals, assumptions, justifications, solutions and contexts read and
// drawn (R19 to R23 and R25 of the mapping record; M1 and M4 of the modular
// plan): each with the cited element's
// texts and its module in a compartment below a line, drawn by the core's
// one geometry; a click on the module opens the package that holds the
// cited element with it selected; and the citations that are not away
// elements said in the Problems panel in English and Japanese.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'modular.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const shown = async (page: Page) => (await hook(page)).diagram?.package ?? null;

async function opened(page: Page, query = '') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

async function toPage(page: Page, point: { x: number; y: number }) {
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  return { x: box.x + point.x * view.scale + view.offsetX, y: box.y + point.y * view.scale + view.offsetY };
}

/** Each away element as the core lays it out: id, kind, identifier and module. */
async function away(page: Page) {
  const { diagram } = await hook(page);
  return diagram!.diagram.nodes.flatMap((node) =>
    node.away
      ? [[node.id, node.kind, node.text.find((line) => line.role === 'identifier')?.text ?? null, node.away.label.map((line) => line.text).join(' ')]]
      : [],
  );
}

test('each away element is drawn with the cited texts and its module below a line', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  expect(await away(page)).toEqual([
    ['away_goal_cited', 'goal', 'BG1', 'Braking'],
    ['away_goal_asserted', 'goal', 'BG2', 'Braking'],
    ['away_goal_interface', 'goal', 'BG2', 'BrakingInterface'],
    ['away_assumption_cited', 'assumption', 'BA1', 'Braking'],
    ['away_assumption_assumed', 'assumption', 'BA1', 'Braking'],
    ['away_justification_cited', 'justification', 'BJ1', 'Braking'],
    ['away_justification_axiomatic', 'justification', 'BJ1', 'Braking'],
    ['away_solution', 'solution', 'BSn1', 'Braking'],
    ['away_solution_interface', 'solution', 'BSn1', 'BrakingInterface'],
    ['away_context', 'context', 'BC1', 'Braking'],
  ]);
  const { diagram } = await hook(page);
  const nodes = diagram!.diagram.nodes;
  // An away assumption is a dome on its compartment; an away goal a rectangle.
  expect(nodes.find((node) => node.id === 'away_assumption_cited')!.shape.type).toBe('dome');
  expect(nodes.find((node) => node.id === 'away_goal_cited')!.shape.type).toBe('rectangle');
  // An away solution a semi-circle on its compartment, an away context a
  // rectangle with its top corners rounded (Table 1:4-1).
  const solution = nodes.find((node) => node.id === 'away_solution')!.shape;
  expect(solution.type).toBe('dome');
  if (solution.type === 'dome') expect(solution.dome).toBeCloseTo(solution.rect.width / 2, 2);
  expect(nodes.find((node) => node.id === 'away_context')!.shape.type).toBe('roundedTop');
  expect(nodes.find((node) => node.id === 'BC1')!.shape.type).toBe('roundedRectangle');
  // The cited goal's statement, not the away Claim's (it has none).
  const statement = nodes.find((node) => node.id === 'away_goal_cited')!.text.filter((line) => line.role === 'statement');
  expect(statement.map((line) => line.text).join(' ')).toBe('The braking system is acceptably safe.');
  // The module identifier is measured by the browser as the core measured it.
  const widths = await page.evaluate(() => {
    const context = document.createElement('canvas').getContext('2d')!;
    const identifier = "'DATUM Measured Mono', 'DATUM Measured Sans', 'DATUM Measured Sans JP'";
    return window.__assuranceForge!.diagram!.diagram.nodes.flatMap((node) =>
      (node.away?.label ?? []).map((line) => {
        context.font = `${line.weight} ${line.size}px ${identifier}`;
        return Math.abs(context.measureText(line.text).width - line.width);
      }),
    );
  });
  expect(widths).toHaveLength(10);
  for (const error of widths) expect(error).toBeLessThanOrEqual(1.5);
});

test('a click on the module opens the package that holds the cited element, with it selected', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  const { diagram } = await hook(page);
  const through = diagram!.diagram.nodes.find((node) => node.id === 'away_goal_interface')!.away!;
  // The symbol: the interface names the module, the package holds the goal.
  const at = await toPage(page, { x: through.symbol.x + through.symbol.width / 2, y: through.symbol.y + through.symbol.height / 2 });
  await page.mouse.click(at.x, at.y);
  await expect.poll(() => shown(page)).toBe('pkg_braking');
  await expect.poll(async () => (await hook(page)).selected).toBe('BG2');

  // A click on the rest of the node selects it, as on any node.
  await opened(page, '&theme=light&lang=en');
  const again = (await hook(page)).diagram!.diagram.nodes.find((node) => node.id === 'away_goal_cited')!;
  const rect = again.shape.rect;
  const above = await toPage(page, { x: rect.x + rect.width / 2, y: rect.y + 4 });
  await page.mouse.click(above.x, above.y);
  await expect.poll(async () => (await hook(page)).selected).toBe('away_goal_cited');
  expect(await shown(page)).toBeNull();
});

for (const [theme, lang] of [
  ['light', 'en'],
  ['dark', 'en'],
  ['light', 'ja'],
  ['dark', 'ja'],
]) {
  test(`away elements are drawn in the ${theme} theme in ${lang}`, async ({ page, browserName }, info) => {
    test.skip(browserName !== 'chromium', 'screenshots are looked at in one browser');
    await opened(page, `&theme=${theme}&lang=${lang}`);
    await expect.poll(async () => (await hook(page)).paints).toBeGreaterThan(0);
    await canvas(page).screenshot({ path: info.outputPath(`away-${theme}-${lang}.png`) });
  });
}

test('the citations that are not away elements are said in the Problems panel', async ({ page }) => {
  await opened(page, '&lang=en');
  await page.getByTestId('problem-counts').getByRole('button').click();
  const rows = page.getByRole('listbox', { name: 'Problems' }).getByRole('option');
  await expect(rows.filter({ hasText: /cites_own is a citation that is not an away element/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /names_nothing is a citation but not an away element/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /other_file cites an element of another file/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /declared_otherwise cites an element of another module but is declared neither/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /reference_cites_goal is a citation but not an away element/ })).toHaveCount(1);
});

test('a click on an away solution or context selects it, and its module opens the cited one', async ({ page }) => {
  await opened(page, '&theme=light&lang=en');
  for (const [id, cited] of [
    ['away_solution', 'BSn1'],
    ['away_context', 'BC1'],
  ] as const) {
    const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === id)!;
    // Inside the arch or the rounded top, at its middle.
    const inside = await toPage(page, { x: node.shape.rect.x + node.shape.rect.width / 2, y: node.shape.rect.y + 6 });
    await page.mouse.click(inside.x, inside.y);
    await expect.poll(async () => (await hook(page)).selected).toBe(id);
    const symbol = node.away!.symbol;
    const at = await toPage(page, { x: symbol.x + symbol.width / 2, y: symbol.y + symbol.height / 2 });
    await page.mouse.click(at.x, at.y);
    await expect.poll(() => shown(page)).toBe('pkg_braking');
    await expect.poll(async () => (await hook(page)).selected).toBe(cited);
    await opened(page, '&theme=light&lang=en');
  }
});

test('the Problems panel says it in Japanese', async ({ page }) => {
  await opened(page, '&lang=ja');
  await page.getByTestId('problem-counts').getByRole('button').click();
  const rows = page.getByRole('listbox', { name: '問題' }).getByRole('option');
  await expect(rows.filter({ hasText: /other_file は別のファイルの要素を引用しています/ })).toHaveCount(1);
  await expect(rows.filter({ hasText: /names_nothing は引用ですが外部要素ではないため/ })).toHaveCount(1);
});
