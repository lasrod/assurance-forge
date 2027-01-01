// The desktop connects the AI tools on this computer (#1619, DI16): each
// with how it is set up, one action, and what changes shown before it is
// done. The shell is stood in for (`?agents=fake`); af-connect's own tests
// hold what is written.

import { expect, test, type Page } from '@playwright/test';
import type { AgentTool } from '../src/core/Core';
import { toggletipSaid } from './patterns';
import { createRequire } from 'node:module';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const RUNS = String.raw`"C:\Program Files\Assurance Forge\af-mcp.exe"`;
const DESKTOP = String.raw`C:\Users\you\AppData\Roaming\Claude\claude_desktop_config.json`;
const OLD = String.raw`C:\old\assurance-forge-mcp.exe --project D:\cases`;
const desktop = { tool: 'claudeDesktop', settings: DESKTOP, copy: `${DESKTOP}.before-assurance-forge-1`, runs: RUNS, entry: 'none', more: [] } as const;
const code = { tool: 'claudeCode', settings: String.raw`C:\Users\you\.claude.json`, copy: null, runs: RUNS, entry: 'none', more: [] } as const;
const codex = { tool: 'codex', settings: String.raw`C:\Users\you\.codex\config.toml`, copy: null, runs: RUNS, entry: 'none', more: [] } as const;

async function opened(page: Page, tools?: AgentTool[], lang = 'en') {
  if (tools) await page.addInitScript((tools) => void (window.__assuranceForgeAgentTools = tools), tools);
  await page.goto(`/?sample=prechecks.sacm.xmi&lang=${lang}&agents=fake`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  const menu = lang === 'ja' ? 'レビュー' : 'Review';
  await page.getByRole('menuitem', { name: menu, exact: true }).click();
  await page.getByRole('menu', { name: menu }).getByRole('menuitem', { name: lang === 'ja' ? 'エージェント…' : 'Agents…' }).click();
  const dialog = page.getByRole('dialog', { name: 'MCP' });
  await expect(dialog.getByTestId('agent-tool').first()).toBeVisible();
  return dialog;
}
const asked = (page: Page) => page.evaluate(() => window.__assuranceForgeAgentToolsAsked ?? []);

test('a tool is connected once the user has seen what changes, and disconnected again', async ({ page }) => {
  const dialog = await opened(page);
  const row = dialog.locator('[data-tool="claudeDesktop"]');
  await expect(row.getByTestId('agent-tool-state')).toHaveText('Not connected');
  await row.getByRole('button', { name: 'Connect Claude Desktop…' }).click();
  const confirm = page.getByRole('dialog', { name: 'Connect Claude Desktop to Assurance Forge?' });
  await expect(confirm.getByTestId('agent-tool-settings')).toContainText(DESKTOP);
  await expect(confirm.getByTestId('agent-tool-runs')).toContainText(RUNS);
  await expect(confirm.getByTestId('agent-tool-copy')).toContainText(`${DESKTOP}.before-assurance-forge-1`);
  await expect(confirm.getByTestId('agent-tool-goes')).toHaveCount(0);
  // Cancelled: nothing asked, and focus back on the button.
  await confirm.getByRole('button', { name: 'Cancel' }).click();
  expect(await asked(page)).toEqual([]);
  await expect(row.getByRole('button', { name: 'Connect Claude Desktop…' })).toBeFocused();

  await page.keyboard.press('Enter');
  await confirm.getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(row.getByTestId('agent-tool-state')).toHaveText('Connected');
  await expect(row.getByTestId('agent-tool-came')).toHaveText('Restart Claude Desktop to use it.');
  expect(await asked(page)).toEqual(['connect claudeDesktop none']);
  // On the name, never on Disconnect, where a second press would undo it.
  await expect(row.locator('strong')).toBeFocused();

  await row.getByRole('button', { name: 'Disconnect Claude Desktop' }).click();
  await expect(row.getByTestId('agent-tool-state')).toHaveText('Not connected');
  await expect(row.getByTestId('agent-tool-came')).toHaveText('Restart Claude Desktop to disconnect it.');
  await expect(row.locator('strong')).toBeFocused();
});

test('Claude Code is connected by its own commands, shown as they are run', async ({ page }) => {
  const dialog = await opened(page, [{ ...code, state: 'other', command: OLD, entry: 'w1', more: ['env'], copy: `${code.settings}.before-assurance-forge-1` }]);
  await dialog.getByRole('button', { name: 'Replace the server in Claude Code…' }).click();
  const confirm = page.getByRole('dialog', { name: 'Replace the Assurance Forge server in Claude Code?' });
  await expect(confirm.getByTestId('agent-tool-goes')).toContainText(OLD);
  // What else goes, by name; and where the old entry is kept.
  await expect(confirm.getByTestId('agent-tool-more')).toContainText('env');
  await expect(confirm.getByTestId('agent-tool-copy')).toContainText(`${code.settings}.before-assurance-forge-1`);
  await expect(confirm.getByTestId('agent-tool-commands')).toContainText(
    `claude mcp remove -s user assurance-forge\nclaude mcp add -s user assurance-forge -- ${RUNS}`,
  );
  await confirm.getByRole('button', { name: 'Replace', exact: true }).click();
  await expect(dialog.getByTestId('agent-tool-came')).toHaveText('New sessions of Claude Code use it.');
  // The shell is told what the user saw, to refuse where it is another by now.
  expect(await asked(page)).toEqual(['connect claudeCode w1']);
});

test('with the bundle and an entry, only the entry goes; and an older bundle is updated from this application’s', async ({ page }) => {
  const dialog = await opened(page, [{ ...desktop, state: 'package', version: '0.5.0', older: true, also: OLD }]);
  const row = dialog.getByTestId('agent-tool');
  await expect(row.getByTestId('agent-tool-state')).toHaveText('Set up twice: the bundle and an entry');
  await row.getByRole('button', { name: 'Remove the entry from Claude Desktop…' }).click();
  const confirm = page.getByRole('dialog', { name: 'Remove the Assurance Forge entry from Claude Desktop?' });
  await expect(confirm.getByTestId('agent-tool-goes')).toContainText(OLD);
  await expect(confirm.getByTestId('agent-tool-runs')).toHaveCount(0);
  await confirm.getByRole('button', { name: 'Remove', exact: true }).click();
  await expect(row.getByTestId('agent-tool-state')).toHaveText('Connected by an older bundle, 0.5.0');
  await row.getByRole('button', { name: 'Update the bundle in Claude Desktop' }).click();
  expect(await page.evaluate(() => window.__assuranceForgeAgentsOpened)).toEqual(['bundle']);
  // By hand, no second server is offered.
  await dialog.getByRole('button', { name: 'Manual setup', exact: true }).click();
  await dialog.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(dialog.getByRole('button', { name: 'Open the bundle' })).toHaveCount(0);
});

test('a change that is refused is said beside its button, which stays', async ({ page }) => {
  const dialog = await opened(page, [{ ...codex, state: 'notConnected' }]);
  await page.evaluate(() => void (window.__assuranceForgeAgentToolsRefuse = { code: 'agent-tool-unwritten', copy: null }));
  const connect = dialog.getByRole('button', { name: 'Connect Codex…' });
  await connect.click();
  await page.getByTestId('agent-tool-confirm').click();
  await expect(dialog.getByTestId('agent-tool-came')).toContainText(`Not done: ${codex.settings} could not be written.`);
  await expect(connect).toBeFocused();
});

test('an older server lost as it is replaced is said to be, with where its entry is, and the tool is not connected', async ({ page }) => {
  const dialog = await opened(page, [{ ...code, state: 'other', command: OLD, entry: 'w1', more: ['env'], copy: `${code.settings}.before-assurance-forge-1` }]);
  await page.evaluate(() => void (window.__assuranceForgeAgentToolsRefuse = { code: 'agent-tool-lost', copy: '/the/copy-2' }));
  await dialog.getByRole('button', { name: 'Replace the server in Claude Code…' }).click();
  await page.getByTestId('agent-tool-confirm').click();
  expect(await asked(page)).toEqual(['connect claudeCode w1']);
  await expect(dialog.getByTestId('agent-tool-came')).toContainText('The old entry is in /the/copy-2.');
  await expect(dialog.getByTestId('agent-tool-state')).toHaveText('Not connected');
});

test('a tool the application cannot connect opens its text to copy; arguments of the user’s own are asked about', async ({ page }) => {
  const dialog = await opened(page, [
    { ...code, state: 'noProgram' },
    { ...codex, state: 'connected', args: ['--allow', 'D:\\cases'], runs: `${RUNS} --allow D:\\cases` },
    { ...desktop, state: 'unreadable' },
  ]);
  await dialog.locator('[data-tool="claudeDesktop"]').getByRole('button', { name: 'Set up by hand: Claude Desktop' }).click();
  await expect(dialog.getByTestId('agents-setup-text')).toBeFocused();
  await expect(dialog.getByTestId('agents-setup-text')).toContainText('mcpServers');
  const tip = dialog.locator('[data-tool="claudeDesktop"]').getByTestId('agent-tool-tip');
  await tip.getByRole('button').click();
  await expect(await toggletipSaid(tip)).toContainText(`${DESKTOP} could not be read as Claude Desktop’s settings.`);
  await page.keyboard.press('Escape');
  await dialog.getByRole('button', { name: 'Disconnect Codex' }).click();
  const confirm = page.getByRole('dialog', { name: 'Disconnect Codex from Assurance Forge?' });
  await expect(confirm.getByTestId('agent-tool-goes')).toContainText('--allow D:\\cases');
  await confirm.getByRole('button', { name: 'Cancel' }).click();
  expect(await asked(page)).toEqual([]);
});

test('coming back to the window reads the tools again, and a button in use never becomes another under the finger', async ({ page }) => {
  const dialog = await opened(page, [{ ...codex, state: 'notConnected' }]);
  await dialog.getByRole('button', { name: 'Connect Codex…' }).focus();
  await page.evaluate((codex) => {
    window.__assuranceForgeAgentTools = [{ ...codex, state: 'connected', args: [] }];
    window.dispatchEvent(new Event('focus'));
  }, codex);
  await expect(dialog.getByTestId('agent-tool-state')).toHaveText('Connected');
  await expect(dialog.getByTestId('agent-tool').locator('strong')).toBeFocused();
});

test('a question answered no after the tool was set up elsewhere leaves focus on the name, and an old result goes', async ({ page }) => {
  const dialog = await opened(page, [{ ...codex, state: 'notConnected' }]);
  const row = dialog.getByTestId('agent-tool');
  await dialog.getByRole('button', { name: 'Connect Codex…' }).click();
  const elsewhere = (tool: AgentTool) =>
    page.evaluate((tool) => {
      window.__assuranceForgeAgentTools = [tool];
      window.dispatchEvent(new Event('focus'));
    }, tool);
  await elsewhere({ ...codex, state: 'connected', args: [] });
  await expect(row).toHaveAttribute('data-state', 'connected');
  await page.getByTestId('agent-tool-cancel').click();
  // Not on Disconnect, which asks nothing.
  await expect(row.locator('strong')).toBeFocused();
  await row.getByRole('button', { name: 'Disconnect Codex' }).click();
  await expect(row.getByTestId('agent-tool-came')).toHaveText('Sessions already open keep it.');
  await elsewhere({ ...codex, state: 'connected', args: [] });
  await expect(row).toHaveAttribute('data-state', 'connected');
  await expect(row.getByTestId('agent-tool-came')).toHaveText('');
});

test('tools that could not be read are said, and read again when asked', async ({ page }) => {
  await page.addInitScript(() => void (window.__assuranceForgeAgentToolsUnread = true));
  await page.goto('/?sample=prechecks.sacm.xmi&lang=en&agents=fake');
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Agents…' }).click();
  await expect(page.getByTestId('agent-tools-unread')).toContainText('Could not check your tools.');
  await page.evaluate(() => void (window.__assuranceForgeAgentToolsUnread = false));
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(page.getByTestId('agent-tool')).toHaveCount(3);
});

for (const lang of ['en', 'ja']) {
  test(`the list and its confirmation stay inside a narrow window, with no accessibility finding (${lang})`, async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 800 });
    const dialog = await opened(page, [{ ...desktop, state: 'package', version: '0.5.0', older: true, also: OLD }, { ...code, state: 'other', command: OLD }, { ...codex, state: 'absent' }], lang);
    const inside = async (testId: string) => {
      const over = await page.getByTestId(testId).evaluate((element) => {
        const box = element.closest('[role="dialog"], dialog')!;
        return { box: box.scrollWidth - box.clientWidth, body: element.scrollWidth - element.clientWidth, right: box.getBoundingClientRect().right };
      });
      expect(over.box).toBeLessThanOrEqual(0);
      expect(over.body).toBeLessThanOrEqual(0);
      expect(over.right).toBeLessThanOrEqual(320);
    };
    const findings = async () => {
      await page.addScriptTag({ path: AXE });
      return page.evaluate(async () => {
        const axe = (window as unknown as { axe: { run(at: string): Promise<{ violations: { id: string }[] }> } }).axe;
        return (await axe.run('[role="dialog"], dialog')).violations.map((each) => each.id);
      });
    };
    await inside('agent-tools');
    expect(await findings()).toEqual([]);
    await dialog.locator('[data-tool="claudeCode"]').getByTestId('agent-tool-act').click();
    await inside('agent-tool-plan');
    await inside('agent-tool-commands');
    expect(await findings()).toEqual([]);
  });
}

test('a tool our plugin connects says so, offers no second server, and tells where the plugin is changed', async ({ page }) => {
  const plugin = { state: 'package', version: null, older: false, also: null } as const;
  const dialog = await opened(page, [{ ...code, ...plugin }, { ...codex, ...plugin }]);
  for (const [tool, client, where] of [
    ['claudeCode', 'Claude Code', 'in Claude Code, with /plugin'],
    ['codex', 'Codex', 'in a terminal, with codex plugin'],
  ] as const) {
    const row = dialog.locator(`[data-tool="${tool}"]`);
    await expect(row).toContainText('Connected by the plugin');
    await expect(row).toHaveAttribute('data-action', '');
    await row.getByRole('button', { name: `About ${client}` }).click();
    await expect(page.getByText(where)).toBeVisible();
    await page.keyboard.press('Escape');
  }
});
