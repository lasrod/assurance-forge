// Agents over MCP in the interface (milestone 5, step 2, G3; DL5 to DL10):
// the setting, off until the user turns it on and kept per user; the
// questions before an agent reads or files, Escape being Not now; what an
// agent files said in the status bar; the agents that called listed. The
// browser has no link yet (step 3): a build for the tests stands one in
// with `?agents=fake`, which asks and files as af-mcp would through the
// desktop.

import { expect, test, type Page } from '@playwright/test';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, language = 'en') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function viewMenu(page: Page, item: string) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  await page.getByRole('menu', { name: 'View' }).getByRole('menuitem', { name: item }).click();
}

const ask = (page: Page, client: string, need: 'read' | 'file') =>
  page.evaluate(([name, wanted]) => window.__assuranceForgeAgents!.ask(name, wanted as 'read' | 'file'), [client, need]);
const answered = (page: Page, id: string) => page.evaluate((asked) => window.__assuranceForgeAgents!.answered(asked), id);
const setting = (page: Page) => page.evaluate(() => window.__assuranceForgeAgents!.setting());

test('Agents (MCP) is off until the user turns it on, and is kept per user', async ({ page }) => {
  await opened(page);
  await viewMenu(page, 'Agents (MCP)…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog).toContainText('Assurance Forge holds no API key and calls no AI service');
  await expect(dialog.getByTestId('agents-state')).toHaveText('Off: no agent can reach this application.');
  await expect(dialog.getByTestId('agents-none')).toHaveText('No agent has called yet.');
  expect(await setting(page)).toEqual({ on: false, always: [] });
  await dialog.getByRole('checkbox', { name: 'Let my own agents reach the case open here' }).check();
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: agents on this computer can ask to reach the case.');
  expect(await setting(page)).toEqual({ on: true, always: [] });
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);
  // The next session hands the shell the setting kept.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => setting(page)).toEqual({ on: true, always: [] });
});

test('the user is asked before an agent reads the case, and Escape is Not now', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Allow Claude Code to read prechecks.sacm.xmi?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText(
    'Claude Code will send what it reads to the model its user set up. Nothing else leaves this computer.',
  );
  await expect(question).toContainText('“Claude Code” is the name the agent gives itself: nothing proves it.');
  await question.getByRole('button', { name: 'While this case is open' }).click();
  await expect(question).toHaveCount(0);
  expect(await answered(page, id)).toBe('whileOpen');
  // The answer that lets nothing through is Escape's.
  const second = await ask(page, 'Codex', 'read');
  await expect(page.getByRole('alertdialog')).toContainText('Allow Codex to read');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect(await answered(page, second)).toBe('notNow');
});

test('filing is asked apart, and Always for this client is kept per user', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'file');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Allow Claude Code to file findings and proposals in this review?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText(
    'Each finding and proposal is named as Claude Code’s. A proposal changes the case only when you accept it.',
  );
  await question.getByRole('button', { name: 'Always for this client' }).click();
  expect(await answered(page, id)).toBe('always');
  // Kept: the next session hands it to the shell.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => setting(page)).toEqual({ on: false, always: ['Claude Code'] });
});

test('what an agent files is said, and the agent is named in the status bar and listed', async ({ page }) => {
  await opened(page);
  await page.evaluate(() => {
    window.__assuranceForgeAgents!.request('Claude Code', 'review_packet', null);
    window.__assuranceForgeAgents!.request('Claude Code', 'file_finding', 'AF-MCP-009');
    window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' });
  });
  await expect(page.getByTestId('status')).toHaveText('Claude Code filed F1 on Goal G3');
  const connected = page.getByTestId('agent-connected');
  await expect(connected).toHaveText('Agent: Claude Code');
  await connected.getByRole('button').click();
  const listed = page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-client');
  await expect(listed).toHaveAttribute('data-client', 'Claude Code');
  await expect(listed).toContainText('may not read the case · may not file');
  // The latest first; a refusal with its code; never the case's text.
  await expect(listed.locator('li').first()).toContainText('file_finding');
  await expect(listed.locator('li').first()).toContainText('refused (AF-MCP-009)');
  await expect(listed.locator('li').nth(1)).toContainText('review_packet');
});

test('the questions are worded in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  const id = await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Claude Code に prechecks.sacm.xmi の読み取りを許可しますか？');
  await question.getByRole('button', { name: '今回のみ' }).click();
  expect(await answered(page, id)).toBe('once');
  await ask(page, 'Claude Code', 'file');
  await expect(page.getByRole('alertdialog')).toContainText('Claude Code にこのレビューへの指摘と提案の記録を許可しますか？');
  await expect(page.getByRole('alertdialog').getByRole('button', { name: 'このクライアントには常に' })).toBeVisible();
});

test('the browser, which has no link yet, offers no Agents (MCP)', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}&lang=en`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const view = page.getByRole('menu', { name: 'View' });
  await expect(view.getByRole('menuitem', { name: 'Appearance' })).toBeVisible();
  await expect(view.getByRole('menuitem', { name: 'Agents (MCP)…' })).toHaveCount(0);
  await expect(page.getByTestId('agent-connected')).toHaveCount(0);
});
