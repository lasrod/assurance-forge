// The setup of each client in Review ▸ Agents… (milestone 5, step 4;
// RA17; #1321): Claude Code, Claude Desktop, Codex, VS Code, Cursor, Gemini
// CLI and any other MCP client, each with what the user runs or pastes, Copy
// giving what is shown, and a (?) saying where it goes; VS Code and Cursor
// with the link that installs af-mcp there. In the desktop af-mcp is the one beside the
// application, which the fake link stands in for (`?agents=fake`, a Windows
// install unless a test says otherwise); in the browser it is the program
// by name, as no page can know where it is.

import { expect, test, type Page } from '@playwright/test';
import type { AgentServer } from '../src/core/Core';
import { toggletipSaid } from './patterns';
import { listenToStatus, statusHeard } from './status-said';
import { exactly } from './waits';
import { createRequire } from 'node:module';

const AXE = createRequire(import.meta.url).resolve('axe-core/axe.min.js');

const SAMPLE = 'prechecks.sacm.xmi';
const WINDOWS = String.raw`C:\Program Files\Assurance Forge\af-mcp.exe`;

declare global {
  interface Window {
    /** What the page wrote to the clipboard, where the test stands one in. */
    __copied?: string[];
    /** The addresses the page opened in a new tab, where the test stands one in. */
    __opened?: string[];
  }
}

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

/** The sample open, a clipboard that records what is written to it, and af-mcp as the desktop would have it (`undefined`: the fake's own). */
async function opened(page: Page, query: string, server?: AgentServer | null) {
  await page.addInitScript((server) => {
    window.__copied = [];
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: async (text: string) => {
          window.__copied!.push(text);
        },
      },
    });
    if (server !== undefined) window.__assuranceForgeAgentsServer = server;
  }, server);
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function agentsDialog(page: Page, menu = 'Review', item = 'Agents…', title = 'Agents (MCP)') {
  await page.getByRole('menuitem', { name: menu, exact: true }).click();
  await page.getByRole('menu', { name: menu }).getByRole('menuitem', { name: item }).click();
  const dialog = page.getByRole('dialog', { name: title });
  await expect(dialog).toBeVisible();
  // The desktop that connects the tools itself (#1619, agent-tools.spec.ts) has the text to copy under Set up by hand.
  const byHand = dialog.getByTestId('agents-by-hand').getByRole('button').first();
  if (await byHand.count()) await byHand.click();
  return dialog;
}

const copied = (page: Page) => page.evaluate(() => window.__copied ?? []);
// What the desktop's shell was asked to open: the fake's record of it.
const opens = (page: Page) => page.evaluate(() => window.__assuranceForgeAgentsOpened ?? []);

test('the desktop sets up each client with af-mcp beside the application, and Copy gives what is shown', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake');
  const dialog = await agentsDialog(page);
  await expect(dialog.getByRole('heading', { name: 'Set up your agent' })).toBeVisible();
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  await expect(clients.getByRole('radio')).toHaveCount(7);
  for (const name of ['Claude Code', 'Claude Desktop', 'Codex', 'VS Code', 'Cursor', 'Gemini CLI', 'Other MCP client']) {
    await expect(clients.getByRole('radio', { name, exact: true })).toHaveCount(1);
  }
  // Claude Code first: the command, the path quoted for Windows.
  await expect(clients.getByRole('radio', { name: 'Claude Code' })).toBeChecked();
  const text = dialog.getByTestId('agents-setup-text');
  await expect(text).toHaveText(`claude mcp add -s user assurance-forge -- "${WINDOWS}"`);
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code' }).click();
  await expect.poll(() => copied(page)).toEqual([`claude mcp add -s user assurance-forge -- "${WINDOWS}"`]);
  await expect(page.getByTestId('status')).toHaveText('Setup for Claude Code copied.');
  const tip = dialog.getByTestId('agents-setup-tip');
  await tip.getByRole('button', { name: 'About the setup for Claude Code' }).click();
  await expect(await toggletipSaid(tip)).toHaveText(
    'Run this in a terminal. Claude Code then starts af-mcp, Assurance Forge’s MCP server, in each of your projects.',
  );
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();

  // Claude Desktop and VS Code: their configuration, as JSON.
  await clients.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  const desktop = JSON.stringify({ mcpServers: { 'assurance-forge': { command: WINDOWS } } }, null, 2);
  await expect(text).toHaveText(desktop);
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Desktop' }).click();
  await expect.poll(async () => (await copied(page)).at(-1)).toBe(desktop);
  await expect(page.getByTestId('status')).toHaveText('Setup for Claude Desktop copied.');
  await dialog.getByTestId('agents-setup-tip').getByRole('button', { name: 'About the setup for Claude Desktop' }).click();
  await expect(await toggletipSaid(dialog.getByTestId('agents-setup-tip'))).toContainText('claude_desktop_config.json');
  await page.keyboard.press('Escape');

  await clients.getByRole('radio', { name: 'VS Code', exact: true }).check();
  const vscode = JSON.stringify({ mcpServers: { 'assurance-forge': { type: 'stdio', command: WINDOWS } } }, null, 2);
  await expect(text).toHaveText(vscode);
  await dialog.getByRole('button', { name: 'Copy the setup for VS Code' }).click();
  await expect.poll(async () => (await copied(page)).at(-1)).toBe(vscode);

  // Any other client: the program.
  await clients.getByRole('radio', { name: 'Other MCP client', exact: true }).check();
  await expect(text).toHaveText(WINDOWS);
  await dialog.getByRole('button', { name: 'Copy the setup for Other MCP client' }).click();
  await expect.poll(async () => (await copied(page)).at(-1)).toBe(WINDOWS);
  // The desktop knows where af-mcp is: no word on where it comes from, and none missing.
  await expect(dialog.getByTestId('agents-setup-web-tip')).toHaveCount(0);
  await expect(dialog.getByTestId('agents-setup-missing')).toHaveCount(0);
});

test('on macOS the path is quoted as a POSIX shell reads it, and af-mcp missing is said', async ({ page }) => {
  const path = '/Applications/Assurance Forge.app/Contents/MacOS/af-mcp';
  await opened(page, '&lang=en&agents=fake', { path, os: 'macos', found: false });
  const dialog = await agentsDialog(page);
  await expect(dialog.getByTestId('agents-setup-text')).toHaveText(`claude mcp add -s user assurance-forge -- '${path}'`);
  await expect(dialog.getByTestId('agents-setup-missing')).toHaveText('af-mcp is not beside this application.');
});

test('a desktop that cannot say where af-mcp is says so, and a copy that fails is said', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake', null);
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText: async () => Promise.reject(new Error('denied')) },
    });
  });
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  const dialog = await agentsDialog(page);
  await expect(dialog.getByTestId('agents-setup-text')).toHaveText('claude mcp add -s user assurance-forge -- af-mcp');
  await expect(dialog.getByTestId('agents-setup-missing')).toHaveText('af-mcp is not beside this application.');
  // The desktop's, not the browser's: no word on getting af-mcp from the desktop.
  await expect(dialog.getByTestId('agents-setup-web-tip')).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code' }).click();
  await expect(page.getByTestId('status')).toHaveText('Could not copy.');
});

test('a long path scrolls in its box and leaves the dialog, Copy and Close inside the window', async ({ page }) => {
  const path = String.raw`C:\Users\someone with a long name\AppData\Local\Programs\Assurance Forge\af-mcp.exe`;
  await opened(page, '&lang=en&agents=fake', { path, os: 'windows', found: true });
  await page.setViewportSize({ width: 800, height: 900 });
  const dialog = await agentsDialog(page);
  const text = dialog.getByTestId('agents-setup-text');
  await expect(text).toHaveText(`claude mcp add -s user assurance-forge -- "${path}"`);
  const box = (await dialog.boundingBox())!;
  expect(box.x).toBeGreaterThanOrEqual(0);
  expect(box.x + box.width).toBeLessThanOrEqual(800);
  for (const inside of [
    dialog.getByRole('button', { name: 'Copy the setup for Claude Code' }),
    dialog.getByRole('button', { name: 'Close' }),
  ]) {
    const b = (await inside.boundingBox())!;
    expect(b.x + b.width).toBeLessThanOrEqual(box.x + box.width);
  }
  // The text is cut, not wrapped: it scrolls sideways.
  expect(await text.evaluate((pre) => pre.scrollWidth > pre.clientWidth)).toBe(true);
});

// #1140: the box a long path scrolls in is a named Tab stop with DATUM's
// ring, so the keyboard scrolls it; axe finds no scroller it cannot reach.
test('a long path is scrolled from the keyboard, in a box named for its setup (#1140)', async ({ page }) => {
  const path = String.raw`C:\Users\someone with a long name\AppData\Local\Programs\Assurance Forge\af-mcp.exe`;
  await opened(page, '&lang=en&agents=fake', { path, os: 'windows', found: true });
  await page.setViewportSize({ width: 800, height: 900 });
  const dialog = await agentsDialog(page);
  const text = dialog.getByRole('group', { name: 'Setup for Claude Code', exact: true });
  await expect(text).toHaveText(`claude mcp add -s user assurance-forge -- "${path}"`);
  expect(await text.evaluate((pre) => pre.scrollWidth > pre.clientWidth)).toBe(true);
  // From the choice of client, Tab reaches the box before its Copy.
  await dialog.getByRole('radio', { name: 'Claude Code', exact: true }).focus();
  await page.keyboard.press('Tab');
  await expect(text).toBeFocused();
  expect(await text.evaluate((pre) => getComputedStyle(pre).outlineStyle)).toBe('solid');
  for (let step = 0; step < 5; step += 1) await page.keyboard.press('ArrowRight');
  await expect.poll(() => text.evaluate((pre) => pre.scrollLeft)).toBeGreaterThan(0);
  await page.keyboard.press('Tab');
  await expect(dialog.getByRole('button', { name: 'Copy the setup for Claude Code' })).toBeFocused();
  // A group, not a landmark: the page's landmarks are as landmarks.spec.ts has them, with the dialog open.
  await expect(dialog.getByRole('region')).toHaveCount(0);
  await page.addScriptTag({ path: AXE });
  const violations = await page.evaluate(async () => {
    const axe = (window as unknown as { axe: { run: (context: Document, options: object) => Promise<{ violations: { id: string; nodes: { target: string[] }[] }[] }> } }).axe;
    const rules = [
      'scrollable-region-focusable',
      'aria-allowed-role',
      'region',
      'landmark-banner-is-top-level',
      'landmark-main-is-top-level',
      'landmark-no-duplicate-banner',
      'landmark-no-duplicate-main',
      'landmark-one-main',
      'landmark-unique',
    ];
    const result = await axe.run(document, { runOnly: { type: 'rule', values: rules } });
    return result.violations.map((violation) => ({ id: violation.id, targets: violation.nodes.map((node) => node.target.join(' ')) }));
  });
  expect(violations).toEqual([]);
});

// #1139: a dialog of controls, a code, status lines and lists, which no
// sentence describes: its title says what it is, and nothing more is read.
test('the dialog is described by nothing, not by its controls, its code or its lists (#1139)', async ({ page }) => {
  await opened(page, '&lang=en');
  const dialog = await agentsDialog(page);
  const on = dialog.getByRole('checkbox', { name: 'Let my agents reach this case' });
  await on.click();
  await expect(on).toBeChecked();
  await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
  await expect(dialog).toHaveAccessibleName('Agents (MCP)');
  await expect(dialog).toHaveAccessibleDescription('');
  await dialog.getByRole('button', { name: 'Copy the pairing code' }).click();
  await expect(dialog.getByTestId('agents-pairing-copied')).toHaveText('Pairing code copied.');
  await expect(dialog).toHaveAccessibleDescription('');
});

test('the browser names the program, af-mcp, and says where it comes from', async ({ page }) => {
  // The browser's own link to agents: no fake.
  await opened(page, '&lang=en');
  const dialog = await agentsDialog(page);
  // The (?) is beside the heading, not part of its name.
  await expect(dialog.getByRole('heading', { name: 'Set up your agent', exact: true })).toBeVisible();
  const text = dialog.getByTestId('agents-setup-text');
  await expect(text).toHaveText('claude mcp add -s user assurance-forge -- af-mcp');
  await expect(dialog.getByTestId('agents-setup-missing')).toHaveCount(0);
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  await clients.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(text).toHaveText(JSON.stringify({ mcpServers: { 'assurance-forge': { command: 'af-mcp' } } }, null, 2));
  // No package in the browser: neither the bundle nor the plugin.
  await expect(dialog.getByTestId('agents-file')).toHaveCount(0);
  await clients.getByRole('radio', { name: 'Other MCP client', exact: true }).check();
  await expect(text).toHaveText('af-mcp');
  await dialog.getByRole('button', { name: 'Copy the setup for Other MCP client' }).click();
  await expect.poll(() => copied(page)).toEqual(['af-mcp']);
  const tip = dialog.getByTestId('agents-setup-web-tip');
  await tip.getByRole('button', { name: 'About af-mcp' }).click();
  await expect(await toggletipSaid(tip)).toHaveText(
    'af-mcp comes with the desktop application; each release also offers it for each system. Not on your PATH? Give its full path.',
  );
  await page.keyboard.press('Escape');
  // Beside it, the release af-mcp comes from, in a new tab: this page, and the case in it, stay (#1321).
  // This build is stamped with no release: the list of them, and no file to download (#1465).
  await expect(dialog.getByTestId('agents-download')).toHaveCount(0);
  const release = dialog.getByRole('link', { name: /^Get af-mcp/ });
  await expect(release).toHaveAttribute('href', 'https://github.com/lasrod/assurance-forge/releases');
  const [tab] = await Promise.all([page.context().waitForEvent('page'), release.click()]);
  await tab.close();
  expect(page.url()).toContain(`sample=${SAMPLE}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
});

// #1465: from the browser's dialog to a paired agent with the dialog's own
// links. The release is what the web build is stamped with; the platform is
// the browser's own word, stood in for here.
const DOWNLOADS = 'https://github.com/lasrod/assurance-forge/releases/download/0.5.0/assurance-forge-0.5.0-';

/** The browser says it runs on `platform`, and what the page opens in a new tab is recorded, not opened. */
async function onPlatform(page: Page, platform: string) {
  await page.addInitScript((platform) => {
    Object.defineProperty(navigator, 'userAgentData', { configurable: true, value: undefined });
    Object.defineProperty(navigator, 'platform', { configurable: true, value: platform });
    window.__opened = [];
    window.open = (url) => {
      window.__opened!.push(String(url));
      return null;
    };
  }, platform);
}

for (const [platform, system, bundle, program] of [
  ['Win32', 'Windows', 'windows-x86_64.mcpb', 'windows-x86_64-af-mcp.exe'],
  ['MacIntel', 'macOS (Apple silicon)', 'macos-aarch64.mcpb', 'macos-aarch64-af-mcp'],
]) {
  test(`the browser on ${system} downloads the bundle for Claude Desktop and af-mcp for any other client (#1465)`, async ({ page }) => {
    await onPlatform(page, platform);
    await opened(page, '&lang=en&agentsRelease=0.5.0');
    const dialog = await agentsDialog(page);
    const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
    await dialog.getByRole('link', { name: `Download af-mcp for ${system}`, exact: true }).click();
    expect(await page.evaluate(() => window.__opened)).toEqual([DOWNLOADS + program]);
    await expect(dialog.getByTestId('agents-download-asked')).toHaveText('Asked your browser to download it.');
    await clients.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
    await expect(dialog.getByTestId('agents-download')).toContainText('Use the bundle or the configuration below, never both.');
    await expect(dialog.getByTestId('agents-download')).toContainText('remove any old assurance-forge entry');
    const help = dialog.getByTestId('agents-download-tip');
    await help.getByRole('button').click();
    await expect(await toggletipSaid(help)).toContainText('remove only assurance-forge under mcpServers');
    await page.keyboard.press('Escape');
    // What was said of the program is not said of the bundle.
    await expect(dialog.getByTestId('agents-download-asked')).toHaveText('');
    await dialog.getByRole('link', { name: `Download the bundle for ${system}`, exact: true }).click();
    expect(await page.evaluate(() => window.__opened)).toEqual([DOWNLOADS + program, DOWNLOADS + bundle]);
    await clients.getByRole('radio', { name: 'Codex', exact: true }).check();
    await expect(dialog.getByTestId('agents-download')).not.toContainText('Use the bundle');
    // Known from the browser: not asked.
    await expect(dialog.getByRole('radiogroup', { name: 'Your system' })).toHaveCount(0);
    await expect(dialog.getByRole('link', { name: /^Release 0\.5\.0/ })).toHaveAttribute('href', 'https://github.com/lasrod/assurance-forge/releases/tag/0.5.0');
  });
}

test('from the first release that has it, the browser offers Assurance Forge Connect, the rest under Manual setup (#1621)', async ({ page }) => {
  await onPlatform(page, 'Win32');
  await opened(page, '&lang=en&agentsRelease=0.7.0');
  // Opened here, not by agentsDialog, which opens Manual setup too.
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: 'Agents…' }).click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('link', { name: 'Download Assurance Forge Connect for Windows', exact: true }).click();
  expect(await page.evaluate(() => window.__opened)).toEqual(['https://github.com/lasrod/assurance-forge/releases/download/0.7.0/assurance-forge-0.7.0-windows-x86_64-connect-setup.exe']);
  await expect(dialog.getByTestId('agents-connect-asked')).toHaveText('Asked your browser to download it.');
  const manual = dialog.getByRole('button', { name: 'Manual setup', exact: true });
  await expect(manual).toHaveAttribute('aria-expanded', 'false');
  await manual.click();
  await expect(dialog.getByRole('link', { name: 'Download af-mcp for Windows', exact: true })).toBeVisible();
});

test('a browser that does not say its system is asked for it, and Linux gets af-mcp in place of a bundle (#1465)', async ({ page }) => {
  await onPlatform(page, 'FreeBSD amd64');
  await opened(page, '&lang=en&agentsRelease=0.5.0');
  const dialog = await agentsDialog(page);
  await dialog.getByRole('radiogroup', { name: 'Your agent' }).getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(dialog.getByRole('link', { name: 'Download the bundle for Windows' })).toBeVisible();
  await dialog.getByRole('radiogroup', { name: 'Your system' }).getByRole('radio', { name: 'Linux', exact: true }).check();
  await expect(dialog.getByTestId('agents-download-file')).toHaveAttribute('href', `${DOWNLOADS}linux-x86_64-af-mcp`);
});

test('the browser’s dialog is three steps, the code’s place kept while agents are off, and it says when nothing answers (#1465)', async ({ page }) => {
  // Every dial fails at once, until the test has one answered; the page's clock is the test's.
  await page.clock.install();
  await page.addInitScript(() => {
    window.WebSocket = class {
      onopen: (() => void) | null = null;
      onclose: (() => void) | null = null;
      onmessage: ((event: { data: string }) => void) | null = null;
      constructor() {
        queueMicrotask(() => ('answered' in window ? this.onopen?.() : this.onclose?.()));
      }
      // An af-mcp given another code: only what it says answers the page, not its taking the connection (#1737).
      send() {
        queueMicrotask(() => this.onmessage?.({ data: JSON.stringify({ challenge: { mcp: '0', proof: '0' } }) }));
      }
      close() {}
    } as unknown as typeof WebSocket;
  });
  await opened(page, '&lang=en&agentsRelease=0.5.0');
  const dialog = await agentsDialog(page);
  await expect(dialog.getByTestId('agents-steps').getByRole('heading', { level: 3 })).toHaveText(['Set up your agent', 'Pair your agent', 'Agents that have called']);
  await expect(dialog.getByTestId('agents-pairing-off')).toContainText('Turn on “Let my agents reach this case” first');
  const copy = dialog.getByRole('button', { name: 'Copy the pairing code' });
  await expect(copy).toHaveAttribute('aria-disabled', 'true');
  await expect(copy).toHaveAccessibleDescription('Turn on “Let my agents reach this case” first');
  const height = async () => (await dialog.boundingBox())!.height;
  const off = await height();
  await dialog.getByTestId('agents-on').click();
  await expect(dialog.getByTestId('agents-on')).toBeChecked();
  await expect(dialog.getByTestId('agents-pairing')).toContainText('Pairing code for your agent');
  expect(Math.abs((await height()) - off)).toBeLessThanOrEqual(1);
  const state = dialog.getByTestId('agents-state');
  await expect(state).toHaveText('On: waiting for your agent to pair with this code.');
  await expect(dialog.getByTestId('agents-unanswered-tip')).toHaveCount(0);
  await expect(async () => {
    await page.clock.runFor(10_000);
    await expect(state).toHaveText('On: no af-mcp has answered. Has your agent paired with this code?', { timeout: exactly(100) });
  }).toPass();
  expect(Math.abs((await height()) - off)).toBeLessThanOrEqual(1);
  const tip = dialog.getByTestId('agents-unanswered-tip');
  await tip.getByRole('button', { name: 'About no af-mcp answering' }).click();
  await expect(await toggletipSaid(tip)).toContainText('older Assurance Forge server');
  // The code given again: it waits again.
  await copy.click();
  await expect(state).toHaveText('On: waiting for your agent to pair with this code.');
  await expect(tip).toHaveCount(0);
  // A dial answered while the (?) has focus: it stays until it is left, so the next key is not the checkbox's.
  await expect(async () => {
    await page.clock.runFor(10_000);
    await expect(tip).toBeVisible({ timeout: exactly(100) });
  }).toPass();
  const about = tip.getByRole('button', { name: 'About no af-mcp answering' });
  await about.focus();
  await page.evaluate(() => Object.assign(window, { answered: true }));
  await page.clock.runFor(10_000);
  await expect(state).not.toHaveText(/no af-mcp has answered/);
  await expect(about).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(tip).toHaveCount(0);
  await expect(dialog.getByTestId('agents-on')).toBeChecked();
});

test('the download is a link that says its file, and an af-mcp of another version is said to be one (#1465)', async ({ page }) => {
  await onPlatform(page, 'Win32');
  // An af-mcp whose first message is none this page knows.
  await page.routeWebSocket(/^ws:\/\/127\.0\.0\.1:/, (socket) => socket.onMessage(() => socket.send(JSON.stringify({ challenge: { version: 2 } }))));
  await opened(page, '&lang=en&agentsRelease=0.5.0');
  const dialog = await agentsDialog(page);
  const download = dialog.getByRole('link', { name: 'Download af-mcp for Windows', exact: true });
  await expect(download).toHaveAttribute('href', `${DOWNLOADS}windows-x86_64-af-mcp.exe`);
  await expect(download).toHaveAccessibleDescription('assurance-forge-0.5.0-windows-x86_64-af-mcp.exe');
  await dialog.getByTestId('agents-on').click();
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: the af-mcp that answered is not a version this page can pair with.');
  await expect(page.getByTestId('agents-button')).toContainText('Agents: cannot pair');
  const tip = dialog.getByTestId('agents-differs-tip');
  await tip.getByRole('button', { name: 'About another version of af-mcp' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('Download af-mcp again as above, set it up in place of the one your agent has, then restart the agent.');
  if (process.env.AF_SHOT) await page.screenshot({ path: process.env.AF_SHOT });
});

test('the download’s label stays inside its button in a narrow window (#1465)', async ({ page }) => {
  await onPlatform(page, 'MacIntel');
  for (const lang of ['en', 'ja']) {
    await page.setViewportSize({ width: 1280, height: 800 });
    await opened(page, `&lang=${lang}&agentsRelease=0.5.0`);
    const dialog = lang === 'en' ? await agentsDialog(page) : await agentsDialog(page, 'レビュー', 'エージェント…', 'エージェント (MCP)');
    await page.setViewportSize({ width: 320, height: 800 });
    await dialog.locator('input[name="agents-setup-client"][value="claudeDesktop"]').check();
    const button = dialog.getByTestId('agents-download-file');
    await expect(button).toBeVisible();
    const spills = await button.evaluate((element) => {
      const text = document.createRange();
      text.selectNodeContents(element);
      const [label, box] = [text.getBoundingClientRect(), element.getBoundingClientRect()];
      // Within a pixel: Firefox counts the whole line box, above and below what is drawn.
      return label.left < box.left || label.right > box.right || label.top < box.top - 1 || label.bottom > box.bottom + 1;
    });
    expect(spills, lang).toBe(false);
  }
});

// Step 1 of docs/roadmap/agent-clients.md (#1321): the browser's install
// links name the program, af-mcp; the page follows one, and the system hands
// it to the client. Not pressed here: no client is installed to take it.
test('the browser offers VS Code and Cursor a link that installs af-mcp by name', async ({ page }) => {
  await opened(page, '&lang=en');
  const dialog = await agentsDialog(page);
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  await clients.getByRole('radio', { name: 'VS Code', exact: true }).check();
  const vscode = dialog.getByRole('button', { name: 'Install in VS Code' });
  await expect(vscode).toHaveAttribute('data-link', `vscode:mcp/install?${encodeURIComponent(JSON.stringify({ name: 'assurance-forge', command: 'af-mcp' }))}`);
  await clients.getByRole('radio', { name: 'Cursor', exact: true }).check();
  await expect(dialog.getByRole('button', { name: 'Install in Cursor' })).toHaveAttribute(
    'data-link',
    `cursor://anysphere.cursor-deeplink/mcp/install?name=assurance-forge&config=${encodeURIComponent(Buffer.from('{"command":"af-mcp"}').toString('base64'))}`,
  );
  await expect(dialog.getByTestId('agents-setup-text')).toHaveText(JSON.stringify({ mcpServers: { 'assurance-forge': { type: 'stdio', command: 'af-mcp' } } }, null, 2));
  for (const name of ['Codex', 'Gemini CLI']) {
    await clients.getByRole('radio', { name, exact: true }).check();
    await expect(dialog.getByTestId('agents-install')).toHaveCount(0);
  }
  await expect(dialog.getByTestId('agents-setup-text')).toHaveText('gemini mcp add -s user assurance-forge af-mcp');
});

test('the desktop has its shell open VS Code’s and Cursor’s install link, and says whether it could', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake');
  const dialog = await agentsDialog(page);
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  await clients.getByRole('radio', { name: 'Codex', exact: true }).check();
  await expect(dialog.getByTestId('agents-setup-text')).toHaveText(`codex mcp add assurance-forge -- "${WINDOWS}"`);
  // In the list of tools, whichever client's text is shown (#1619), and not twice.
  await expect(dialog.getByTestId('agents-install')).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Install in VS Code' }).click();
  await expect.poll(() => opens(page)).toEqual(['vscode']);
  await expect(page.getByTestId('status')).toHaveText('VS Code opened.');
  const tip = dialog.getByTestId('agents-install-tip').first();
  await tip.getByRole('button', { name: 'About installing in VS Code' }).click();
  await expect(await toggletipSaid(tip)).toHaveText(
    'Opens VS Code, which asks you before it adds af-mcp as assurance-forge. Where VS Code is not installed, nothing opens.',
  );
  await page.keyboard.press('Escape');
  await dialog.getByRole('button', { name: 'Install in Cursor' }).click();
  await expect.poll(() => opens(page)).toEqual(['vscode', 'cursor']);
  await expect(page.getByTestId('status')).toHaveText('Cursor opened.');
});

// The desktop packages (#793, DI11): the bundle and the plugin the package
// carries, each with its client, opened by the shell; the page names which.
test('the desktop offers the bundle and the plugin its package carries, and the shell opens them', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake');
  const dialog = await agentsDialog(page);
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  // Claude Code: the plugin's folder.
  await dialog.getByRole('button', { name: 'Show the plugin' }).click();
  await expect.poll(() => opens(page)).toEqual(['plugin']);
  await expect(page.getByTestId('status')).toHaveText('Plugin folder opened.');
  const tip = dialog.getByTestId('agents-file-tip');
  await tip.getByRole('button', { name: 'About the plugin' }).click();
  await expect(await toggletipSaid(tip)).toContainText('/plugin marketplace add');
  await page.keyboard.press('Escape');
  await expect(dialog.getByRole('button', { name: 'Open the bundle' })).toHaveCount(0);
  // Claude Desktop: the bundle, which it installs from.
  await clients.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(dialog.getByRole('button', { name: 'Show the plugin' })).toHaveCount(0);
  await dialog.getByRole('button', { name: 'Open the bundle' }).click();
  await expect.poll(() => opens(page)).toEqual(['plugin', 'bundle']);
  await expect(page.getByTestId('status')).toHaveText('Bundle opened.');
  // The others: neither.
  for (const name of ['Codex', 'VS Code', 'Cursor', 'Gemini CLI', 'Other MCP client']) {
    await clients.getByRole('radio', { name, exact: true }).check();
    await expect(dialog.getByTestId('agents-file')).toHaveCount(0);
  }
});

test('a file the shell could not open is said', async ({ page }) => {
  await page.addInitScript(() => {
    window.__assuranceForgeAgentsOpenFails = true;
  });
  await opened(page, '&lang=en&agents=fake');
  const dialog = await agentsDialog(page);
  await dialog.getByRole('radiogroup', { name: 'Your agent' }).getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await dialog.getByRole('button', { name: 'Open the bundle' }).click();
  await expect(page.getByTestId('status')).toHaveText('Could not open the bundle.');
});

test('a Windows path PowerShell or cmd would expand gets a command for each, each copied as shown', async ({ page }) => {
  const path = String.raw`C:\Users\a$b%c%\Assurance Forge\af-mcp.exe`;
  await opened(page, '&lang=en&agents=fake', { path, os: 'windows', found: true });
  const dialog = await agentsDialog(page);
  const texts = dialog.getByTestId('agents-setup-text');
  await expect(dialog.getByTestId('agents-setup-shell')).toHaveText(['PowerShell', 'Command Prompt']);
  const powershell = `claude mcp add -s user assurance-forge -- '${path}'`;
  const cmd = String.raw`claude mcp add -s user assurance-forge -- "C:\Users\a$b"^%"c"^%"\Assurance Forge\af-mcp.exe"`;
  await expect(texts).toHaveText([powershell, cmd]);
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code (PowerShell)' }).click();
  await expect(page.getByTestId('status')).toHaveText('Setup for Claude Code (PowerShell) copied.');
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code (Command Prompt)' }).click();
  await expect.poll(() => copied(page)).toEqual([powershell, cmd]);
  // One (?) for the client, not one per shell.
  await expect(dialog.getByTestId('agents-setup-tip')).toHaveCount(1);
  // The JSON passes through no shell: one.
  await dialog.getByRole('radiogroup', { name: 'Your agent' }).getByRole('radio', { name: 'VS Code', exact: true }).check();
  await expect(texts).toHaveCount(1);
  await expect(dialog.getByTestId('agents-setup-shell')).toHaveCount(0);
});

test('an AppImage gives no path to copy and says why', async ({ page }) => {
  await opened(page, '&lang=en&agents=fake', {
    path: '/tmp/.mount_AssuraXyZ/usr/bin/af-mcp',
    os: 'linux',
    found: true,
    bundle: '/tmp/.mount_AssuraXyZ/usr/lib/Assurance Forge/agents/assurance-forge-0.4.0-linux-x86_64.mcpb',
    plugin: '/tmp/.mount_AssuraXyZ/usr/lib/Assurance Forge/agents/claude-code',
    temporary: 'appImage',
  });
  const dialog = await agentsDialog(page);
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  for (const name of ['Claude Code', 'Claude Desktop', 'VS Code', 'Other MCP client']) {
    await clients.getByRole('radio', { name, exact: true }).check();
    await expect(dialog.getByTestId('agents-setup-text')).toHaveCount(0);
    await expect(dialog.getByTestId('agents-setup-temporary')).toContainText('af-mcp’s path lasts only while this AppImage runs.');
  }
  const tip = dialog.getByTestId('agents-setup-temporary-tip');
  await tip.getByRole('button', { name: 'About af-mcp’s path' }).click();
  await expect(await toggletipSaid(tip)).toContainText('--appimage-extract');
  await page.keyboard.press('Escape');
  // The plugin's marketplace would be added by a path that goes: not offered.
  await clients.getByRole('radio', { name: 'Claude Code', exact: true }).check();
  await expect(dialog.getByTestId('agents-file')).toHaveCount(0);
  // Claude Desktop has no Linux version: the bundle is not offered either.
  await clients.getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(dialog.getByTestId('agents-file')).toHaveCount(0);
});

test('a translocated macOS application says to move it, and still offers the bundle', async ({ page }) => {
  const contents = '/private/var/folders/xy/T/AppTranslocation/6F2C/d/Assurance Forge.app/Contents';
  await opened(page, '&lang=en&agents=fake', {
    path: `${contents}/MacOS/af-mcp`,
    os: 'macos',
    found: true,
    bundle: `${contents}/Resources/agents/assurance-forge-0.4.0-macos-aarch64.mcpb`,
    plugin: `${contents}/Resources/agents/claude-code`,
    temporary: 'translocated',
  });
  const dialog = await agentsDialog(page);
  await expect(dialog.getByTestId('agents-setup-text')).toHaveCount(0);
  await expect(dialog.getByTestId('agents-setup-temporary')).toContainText('macOS runs this copy of Assurance Forge from a temporary folder.');
  const tip = dialog.getByTestId('agents-setup-temporary-tip');
  await tip.getByRole('button', { name: 'About af-mcp’s path' }).click();
  await expect(await toggletipSaid(tip)).toContainText('Move Assurance Forge to Applications');
  await page.keyboard.press('Escape');
  // Claude Desktop installs its own copy of the bundle; the plugin's folder would go.
  await expect(dialog.getByTestId('agents-file')).toHaveCount(0);
  await dialog.getByRole('radiogroup', { name: 'Your agent' }).getByRole('radio', { name: 'Claude Desktop', exact: true }).check();
  await expect(dialog.getByRole('button', { name: 'Open the bundle' })).toBeVisible();
});

test('the setup is in Japanese, the clients by their own names', async ({ page }) => {
  await opened(page, '&lang=ja&agents=fake');
  const dialog = await agentsDialog(page, 'レビュー', 'エージェント…', 'エージェント (MCP)');
  await expect(dialog.getByRole('heading', { name: 'エージェントの設定' })).toBeVisible();
  const clients = dialog.getByRole('radiogroup', { name: 'あなたのエージェント' });
  await expect(clients.getByRole('radio')).toHaveCount(7);
  await expect(clients.getByRole('radio', { name: 'その他の MCP クライアント', exact: true })).toHaveCount(1);
  await dialog.getByRole('button', { name: 'Claude Code の設定をコピー' }).click();
  await expect(page.getByTestId('status')).toHaveText('Claude Code の設定をコピーしました。');
  // The install link, named in Japanese, the client by its own name (#1321).
  await dialog.getByRole('button', { name: 'Cursor にインストール' }).click();
  await expect(page.getByTestId('status')).toHaveText('Cursor を開きました。');
});

test('the pairing code’s Copy is named for what it copies, and a copy that fails is said (#1121)', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=en&agents=fake');
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } }));
  const dialog = await agentsDialog(page);
  // Each Copy says what it copies; none is named just Copy.
  await expect(dialog.getByRole('button', { name: 'Copy', exact: true })).toHaveCount(0);
  const copy = dialog.getByRole('button', { name: 'Copy the pairing code' });
  await expect(copy).toHaveText('Copy');
  await copy.click();
  await expect(page.getByTestId('status')).toHaveText('Pairing code copied.');
  expect(await copied(page)).toEqual(['K7QM-4TXD-9PWR-H2FB']);
  // No clipboard: said, as the setup's Copy says it.
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: undefined }));
  await copy.click();
  await expect(page.getByTestId('status')).toHaveText('Could not copy.');
  // Copied again, then refused by the browser: said too.
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async () => undefined } }));
  await copy.click();
  await expect(page.getByTestId('status')).toHaveText('Pairing code copied.');
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async () => Promise.reject(new Error('denied')) } }));
  await copy.click();
  await expect(page.getByTestId('status')).toHaveText('Could not copy.');
});

test('in Japanese, the pairing code’s Copy is named for what it copies (#1121)', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=ja&agents=fake');
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } }));
  const dialog = await agentsDialog(page, 'レビュー', 'エージェント…', 'エージェント (MCP)');
  await expect(dialog.getByRole('button', { name: 'コピー', exact: true })).toHaveCount(0);
  await expect(dialog.getByRole('button', { name: 'ペアリングコードをコピー' })).toHaveText('コピー');
});

// #1133: the status line is behind the dialog's scrim, so a Copy's result is
// shown beside the Copy, in the dialog, and said once: there, not by the
// status line as well.
test('a Copy’s result is shown beside it in the dialog and said once, copied or not (#1133)', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=en&agents=fake');
  await listenToStatus(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } }));
  const dialog = await agentsDialog(page);
  const copy = dialog.getByRole('button', { name: 'Copy the pairing code' });
  const result = dialog.getByTestId('agents-pairing-copied');
  await expect(result).toHaveText('');
  const before = (await copy.boundingBox())!;
  await copy.click();
  await expect(result).toHaveText('Pairing code copied.');
  await expect(result).toBeVisible();
  // Beside the button, on its line: not a status line a window away.
  const [button, said] = [(await copy.boundingBox())!, (await result.boundingBox())!];
  // Under the button's line, its own kept from the start: the Copy pressed has not moved.
  expect(said.y).toBeGreaterThanOrEqual(button.y + button.height);
  expect(said.y - (button.y + button.height)).toBeLessThan(16);
  expect(button).toEqual(before);
  await expect.poll(() => statusHeard(page)).toEqual(['Pairing code copied.']);
  // Refused: DATUM's sign for an error, in the error tone, and said.
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async () => Promise.reject(new Error('denied')) } }));
  await copy.click();
  await expect(result).toHaveText('Could not copy.');
  await expect(result.locator('.datum-status[data-tone="error"]')).toBeVisible();
  await expect.poll(() => statusHeard(page)).toEqual(['Pairing code copied.', 'Could not copy.']);
  // The same again is said again.
  await copy.click();
  await expect.poll(() => statusHeard(page)).toEqual(['Pairing code copied.', 'Could not copy.', 'Could not copy.']);
  // A setup's Copy says it beside its own Copy; the pairing code's result goes.
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async () => undefined } }));
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code' }).click();
  await expect(dialog.getByTestId('agents-setup-copied')).toHaveText('Setup for Claude Code copied.');
  await expect(dialog.getByTestId('agents-setup-copied')).toBeVisible();
  await expect(result).toHaveText('');
  await expect.poll(async () => (await statusHeard(page)).at(-1)).toBe('Setup for Claude Code copied.');
  expect(await statusHeard(page)).toHaveLength(4);
  await page.screenshot({ path: test.info().outputPath('agents-copied.png') });
  // Another client chosen and chosen back: the result is not shown or said again.
  const clients = dialog.getByRole('radiogroup', { name: 'Your agent' });
  await clients.getByRole('radio', { name: 'VS Code', exact: true }).check();
  await expect(dialog.getByTestId('agents-setup-copied')).toHaveText('');
  await clients.getByRole('radio', { name: 'Claude Code', exact: true }).check();
  await expect(dialog.getByTestId('agents-setup-copied')).toHaveText('');
  // Closed: the status line holds it for assistive technology again, without saying it again.
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Setup for Claude Code copied.');
  await expect(page.getByTestId('status')).not.toHaveAttribute('aria-hidden', 'true');
  await page.waitForTimeout(500);
  expect(await statusHeard(page)).toHaveLength(4);
});

test('in Japanese, a Copy’s result is shown beside it (#1133)', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=ja&agents=fake');
  await page.evaluate(() => window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } }));
  const dialog = await agentsDialog(page, 'レビュー', 'エージェント…', 'エージェント (MCP)');
  const copy = dialog.getByRole('button', { name: 'ペアリングコードをコピー' });
  await copy.click();
  await expect(dialog.getByTestId('agents-pairing-copied')).toHaveText('ペアリングコードをコピーしました。');
  await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: undefined }));
  await copy.click();
  await expect(dialog.getByTestId('agents-pairing-copied')).toHaveText('コピーできませんでした。');
});

test('the status after closing Agents agrees with the latest Copy when the first one was delayed', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, '&lang=en&agents=fake');
  await page.evaluate(() => {
    window.__assuranceForgeAgents!.link({ listening: true, failed: null, pairing: { code: 'K7QM4TXD9PWRH2FB', state: 'dialing', refused: null } });
    let first = true;
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        writeText: async () => {
          if (!first) return;
          first = false;
          await new Promise<void>((resolve) => window.addEventListener('refuse-copy', () => resolve(), { once: true }));
          throw new Error('denied');
        },
      },
    });
  });
  const dialog = await agentsDialog(page);
  await dialog.getByRole('button', { name: 'Copy the pairing code' }).click();
  await dialog.getByRole('button', { name: 'Copy the setup for Claude Code' }).click();
  await expect(dialog.getByTestId('agents-setup-copied')).toHaveText('Setup for Claude Code copied.');
  await page.evaluate(() => window.dispatchEvent(new Event('refuse-copy')));
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('status')).toHaveText('Setup for Claude Code copied.');
});
