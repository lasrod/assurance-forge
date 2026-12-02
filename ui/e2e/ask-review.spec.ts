// Asking the user's own agent to review, and View ▸ Development mode
// (milestone 5, step 2; DL16 to DL18): the review packet is offered only in
// Development mode, kept per user; Ask an agent to review… is offered while
// Agents (MCP) is on, records a review request with the nodes it covers,
// hands it and the selection to the shell for `review_request`, and copies a
// sentence for the agent's chat. The browser has no link yet (step 3): a
// build for the tests stands one in with `?agents=fake`.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const told = (page: Page) => page.evaluate(() => window.__assuranceForgeAgents!.told());

declare global {
  interface Window {
    /** What the page wrote to the clipboard, where the test stands one in. */
    __copied?: string[];
  }
}

async function opened(page: Page, query = '&lang=en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Agents (MCP) kept on, the fake link in, and a clipboard that records what is written to it. */
async function withAgents(page: Page, language = 'en') {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    window.__copied = [];
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: async (text: string) => {
          window.__copied!.push(text);
        },
      },
    });
  });
  await opened(page, `&lang=${language}&agents=fake`);
}

async function select(page: Page, name: RegExp, id: string) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function toggleDevelopment(page: Page) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true }).click();
  await page.keyboard.press('Escape');
}

test('the review packet is offered only in Development mode, which is kept per user', async ({ page }) => {
  await opened(page);
  await select(page, /\bG3$/, 'G3');
  const review = page.getByTestId('element-review');
  // Off by default: the rest of the Review section stays.
  await expect(review.getByTestId('element-review-file')).toBeVisible();
  await expect(review.getByTestId('element-review-passes')).toBeVisible();
  await expect(review.getByTestId('element-review-packet')).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.development.v1'))).toBeNull();

  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const item = page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true });
  await expect(item).toHaveAttribute('aria-checked', 'false');
  await item.click();
  await page.keyboard.press('Escape');
  await review.getByTestId('element-review-packet').click();
  await expect(page.getByTestId('packet-dialog')).toBeVisible();
  await page.getByRole('dialog').getByRole('button', { name: 'Close' }).click();

  // Kept: the next session has it on.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await select(page, /\bG3$/, 'G3');
  await expect(review.getByTestId('element-review-packet')).toBeVisible();
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await expect(page.getByRole('menuitemcheckbox', { name: 'Development mode', exact: true })).toHaveAttribute('aria-checked', 'true');
  await page.keyboard.press('Escape');
  await toggleDevelopment(page);
  await expect(review.getByTestId('element-review-packet')).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem('assurance-forge.development.v1'))).toBe('false');
});

test('Ask an agent to review… is not offered while Agents (MCP) is off', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake');
  await select(page, /\bG3$/, 'G3');
  await expect(page.getByTestId('element-review-file')).toBeVisible();
  await expect(page.getByTestId('element-review-ask')).toHaveCount(0);
  // Nothing is handed to the shell either.
  expect(await told(page)).toEqual({ asked: null, selected: null });
});

test('asking records the request with what is under the node, and copies the sentence', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG2$/, 'G2');
  // The selection is handed to the shell for review_request.
  await expect.poll(async () => (await told(page)).selected).toBe('G2');
  await page.getByTestId('element-review-ask').click();
  const dialog = page.getByRole('dialog', { name: 'Ask an agent to review Goal G2' });
  await expect(dialog.getByTestId('ask-review-intro')).toHaveText(
    'Assurance Forge calls no AI itself: your own agent does the review when you ask it in its chat.',
  );
  await expect(dialog.getByTestId('ask-review-next')).toContainText('recorded as R1');
  // G2 has G4 under it, and G4 its six Solutions.
  await dialog.getByRole('radio', { name: 'It and everything under it (7 more)' }).check();
  await dialog.getByTestId('ask-review-ask').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText(
    'Review request R1 recorded. Paste the sentence copied to the clipboard into your agent’s chat.',
  );
  expect(await page.evaluate(() => window.__copied)).toEqual([
    'Review the elements I asked for in Assurance Forge (request R1: Goal G2 and the 7 elements under it).',
  ]);
  await expect.poll(async () => (await told(page)).asked?.nodes).toEqual(['G2', 'G4', 'Sn1', 'Sn2', 'Sn3', 'Sn4', 'Sn5', 'Sn6']);
  const asked = (await told(page)).asked!;
  expect(asked.id).toBe('R1');
  expect(asked.scope).toBe('branch');
  expect(asked.at).toBeGreaterThan(0);

  // The next request replaces it: from the node's menu, the whole case.
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === 'G3')!;
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  await page.mouse.click(
    box.x + (node.bounds.x + node.bounds.width / 2) * view.scale + view.offsetX,
    box.y + (node.bounds.y + node.bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' }).click();
  const second = page.getByRole('dialog', { name: 'Ask an agent to review Goal G3' });
  // Nothing is under G3: that choice says why it cannot be made.
  await expect(second.getByRole('radio', { name: /It and everything under it/ })).toBeDisabled();
  await second.getByRole('radio', { name: /^The whole case/ }).check();
  await second.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('status')).toHaveText(/^Review request R2 recorded\./);
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R2');
  const whole = (await told(page)).asked!;
  expect(whole.scope).toBe('case');
  expect(whole.nodes[0]).toBe('G1');
  expect(whole.nodes).toHaveLength(new Set(whole.nodes).size);
  expect(await page.evaluate(() => window.__copied!.at(-1))).toBe(
    `Review the elements I asked for in Assurance Forge (request R2: the whole case, ${whole.nodes.length} elements).`,
  );
  expect((await told(page)).selected).toBe('G3');
});

test('a clipboard that refuses leaves the sentence in the status bar', async ({ page }) => {
  await withAgents(page);
  await page.evaluate(() => {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText: () => Promise.reject(new Error('denied')) },
    });
  });
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-ask').click();
  await page.getByTestId('ask-review-ask').click();
  await expect(page.getByTestId('status')).toHaveText(
    'Review request R1 recorded. Tell your agent: “Review the elements I asked for in Assurance Forge (request R1: Goal G3).”',
  );
  await expect.poll(async () => (await told(page)).asked?.nodes).toEqual(['G3']);
});

test('not offered while a proposal is open, when an agent files nothing', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3$/, 'G3');
  await expect(page.getByTestId('element-review-ask')).toBeVisible();
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('element-review-proposing')).toBeVisible();
  await expect(page.getByTestId('element-review-ask')).toHaveCount(0);
  // Nor from the node's menu.
  const node = (await hook(page)).diagram!.diagram.nodes.find((candidate) => candidate.id === 'G3')!;
  const box = (await canvas(page).boundingBox())!;
  const view = (await hook(page)).viewport!;
  await page.mouse.click(
    box.x + (node.bounds.x + node.bounds.width / 2) * view.scale + view.offsetX,
    box.y + (node.bounds.y + node.bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Move…' })).toBeVisible();
  await expect(page.getByRole('menu').getByRole('menuitem', { name: 'Ask an agent to review…' })).toHaveCount(0);
});

test('closing the case drops the request, and the shell is told none', async ({ page }) => {
  await withAgents(page);
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-ask').click();
  await page.getByTestId('ask-review-ask').click();
  await expect.poll(async () => (await told(page)).asked?.id).toBe('R1');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close' }).click();
  await expect.poll(async () => (await hook(page))?.revision ?? null).toBeNull();
  // Held for a moment: an effect that sends the old request again would land by now.
  await page.waitForTimeout(300);
  expect(await told(page)).toEqual({ asked: null, selected: null });
});

test('in Japanese', async ({ page }) => {
  await withAgents(page, 'ja');
  await select(page, /\bG3$/, 'G3');
  await page.getByTestId('element-review-ask').click();
  const dialog = page.getByRole('dialog');
  await expect(dialog.getByTestId('ask-review-intro')).toHaveText(
    'Assurance Forge 自体は AI を呼び出しません。レビューは、あなたがチャットで依頼したときに、あなた自身のエージェントが行います。',
  );
  await dialog.getByTestId('ask-review-ask').click();
  expect(await page.evaluate(() => window.__copied)).toEqual(['Assurance Forge で依頼した要素をレビューしてください（依頼 R1：ゴール G3）。']);
});
