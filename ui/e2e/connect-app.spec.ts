// Assurance Forge Connect's window (#1621): the desktop's list of AI tools
// for a person who uses the web application. The shell is stood in for
// (src/connect/fakeShell.ts); agent-tools.spec.ts holds what the list does.

import { createRequire } from 'node:module';
import { expect, test, type Page } from '@playwright/test';
import type { AgentServer, AgentTool } from '../src/core/Core';
import type {} from '../src/connect/fakeShell';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');
const HERE = { path: String.raw`C:\Connect here\af-mcp.exe`, os: 'windows', found: true, bundle: null, plugin: null, temporary: null } satisfies AgentServer;

async function opened(page: Page, { server, tools, lang = 'en', refuse = false }: { server?: AgentServer | null; tools?: AgentTool[]; lang?: string; refuse?: boolean } = {}) {
  await page.addInitScript(
    ({ server, tools, refuse }) => {
      if (server !== undefined) window.__assuranceForgeConnectServer = server;
      if (tools) window.__assuranceForgeAgentTools = tools;
      if (refuse) window.__assuranceForgeConnectRefuse = true;
    },
    { server, tools, refuse },
  );
  await page.goto(`/connect/index.html?lang=${lang}`);
  await expect(page.getByRole('heading', { name: 'Assurance Forge Connect', level: 1 })).toBeVisible();
}
const asked = (page: Page) => page.evaluate(() => window.__assuranceForgeConnectAsked ?? []);

test('a tool is connected, the browser opened, and the window closed', async ({ page }) => {
  await opened(page);
  await expect(page.getByTestId('connect-version')).toHaveText('0.7.0');
  await page.getByRole('button', { name: 'Connect Codex…' }).click();
  await page.getByRole('dialog', { name: 'Connect Codex to Assurance Forge?' }).getByRole('button', { name: 'Connect', exact: true }).click();
  await expect(page.locator('[data-tool="codex"]').getByTestId('agent-tool-state')).toHaveText('Connected');
  expect(await page.evaluate(() => window.__assuranceForgeAgentToolsAsked)).toEqual(['connect codex none']);
  await page.getByRole('button', { name: 'Install in VS Code' }).click();
  await expect(page.getByTestId('connect-said')).toHaveText('VS Code opened.');
  // Said of VS Code, and not once another tool is changed.
  await page.getByRole('button', { name: 'Disconnect Codex' }).click();
  await expect(page.locator('[data-tool="codex"]').getByTestId('agent-tool-state')).toHaveText('Not connected');
  await expect(page.getByTestId('connect-said')).toHaveText('');
  await page.getByRole('button', { name: 'Open Assurance Forge' }).click();
  await page.getByRole('button', { name: 'Close' }).click();
  expect(await asked(page)).toEqual(['vscode', 'web', 'quit']);
});

test('what the system could not open is said', async ({ page }) => {
  await opened(page, { refuse: true });
  await page.getByRole('button', { name: 'Open Assurance Forge' }).click();
  await expect(page.getByTestId('connect-said')).toHaveText('Could not open your browser.');
  await page.getByRole('button', { name: 'Install in Cursor' }).click();
  await expect(page.getByTestId('connect-said')).toHaveText('Could not open Cursor.');
});

test('an older bundle is updated by the browser’s download', async ({ page }) => {
  const tool: AgentTool = { tool: 'claudeDesktop', settings: null, copy: null, runs: 'x', entry: 'none', more: [], state: 'package', version: '0.5.0', older: true, also: null };
  await opened(page, { tools: [tool] });
  await page.locator('[data-tool="claudeDesktop"]').getByTestId('agent-tool-act').click();
  await expect(page.getByTestId('connect-said')).toHaveText('Your browser downloads the bundle. Open it to update Claude Desktop.');
  expect(await asked(page)).toEqual(['bundle']);
});

test('a tool that cannot be connected opens its text, with af-mcp’s own path', async ({ page }) => {
  const tool: AgentTool = { tool: 'codex', settings: 'config.toml', copy: null, runs: 'x', entry: null, more: [], state: 'unreadable' };
  await opened(page, { server: HERE, tools: [tool] });
  await page.locator('[data-tool="codex"]').getByTestId('agent-tool-act').click();
  const text = page.getByRole('group', { name: 'Setup for Codex' });
  await expect(text).toBeFocused();
  await expect(text).toHaveText(String.raw`codex mcp add assurance-forge -- "C:\Connect here\af-mcp.exe"`);
});

test('where af-mcp is missing, or its place does not last, nothing is offered', async ({ page }) => {
  await opened(page, { server: { ...HERE, found: false } });
  await expect(page.getByTestId('connect-missing')).toHaveText('af-mcp is missing. Install Assurance Forge Connect again.');
  await expect(page.getByTestId('agent-tools')).toHaveCount(0);
  await page.close();
});

test('run from the disk image, it says to move it', async ({ page }) => {
  await opened(page, { server: { ...HERE, os: 'macos', temporary: 'translocated' } });
  await expect(page.getByTestId('connect-temporary')).toContainText('macOS runs Assurance Forge Connect from a temporary folder.');
  await expect(page.getByTestId('agent-tools')).toHaveCount(0);
});

for (const lang of ['en', 'ja'])
  for (const width of [640, 320])
    test(`the window fits ${width} px, with no accessibility finding (${lang})`, async ({ page }) => {
      await page.setViewportSize({ width, height: 640 });
      await opened(page, { lang });
      await expect(page.getByTestId('agent-tool').first()).toBeVisible();
      await page.getByTestId('connect-by-hand').getByRole('button').first().click();
      expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
      await expect(page.getByTestId('connect-close')).toBeInViewport();
      await page.addScriptTag({ path: AXE });
      const found = await page.evaluate(async () => {
        const axe = (window as unknown as { axe: { run: () => Promise<{ violations: { id: string; nodes: { html: string }[] }[] }> } }).axe;
        return (await axe.run()).violations.map((each) => `${each.id}: ${each.nodes[0].html}`);
      });
      expect(found).toEqual([]);
    });

test('changing the client clears the previous setup’s copy confirmation', async ({ page }) => {
  await page.addInitScript(() => Object.defineProperty(navigator, 'clipboard', { value: { writeText: async () => {} } }));
  await opened(page);
  const manual = page.getByTestId('connect-by-hand');
  await manual.getByRole('button').first().click();
  await manual.getByRole('button', { name: 'Copy the setup for Claude Desktop' }).click();
  await expect(page.getByTestId('connect-said')).toHaveText('Setup for Claude Desktop copied.');
  await manual.getByRole('radio', { name: 'Codex' }).check();
  await expect(page.getByTestId('connect-said')).toHaveText('');
});

test('a late clipboard answer cannot hide a later install failure', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      value: {
        writeText: () => new Promise<void>((resolve) => {
          window.addEventListener('finish-copy', () => resolve(), { once: true });
        }),
      },
    });
  });
  await opened(page, { refuse: true });
  const manual = page.getByTestId('connect-by-hand');
  await manual.getByRole('button').first().click();
  await manual.getByRole('button', { name: 'Copy the setup for Claude Desktop' }).click();
  await page.getByRole('button', { name: 'Install in Cursor' }).click();
  const said = page.getByTestId('connect-said');
  await expect(said).toHaveText('Could not open Cursor.');
  await page.evaluate(() => window.dispatchEvent(new Event('finish-copy')));
  await expect(said).toHaveText('Could not open Cursor.');
});
