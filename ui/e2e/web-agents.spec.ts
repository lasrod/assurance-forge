// The web link (milestone 5, step 3; WL1 to WL12): the page and a real
// af-mcp, launched here and driven as an agent's client would drive it over
// stdio. View ▸ Agents (MCP)… shows the pairing code once Agents (MCP) is
// on; the agent pairs with it; the page asks the user before the agent
// reads and before it files; what it files arrives as it is filed. And the
// controls: a page of an origin af-mcp does not allow is never paired, and a
// code af-mcp was not given is refused by the page.
//
// af-mcp is built first (`cargo build -p af-mcp`; CI's Interface job does);
// AF_MCP_BIN names another binary. Without one these tests are skipped
// outside CI, and fail in it. AF_WEBLINK_SHOTS names a folder to save the
// dialog's screenshots in, light and dark, English and Japanese.

import { expect, test, type Locator, type Page } from '@playwright/test';
import { spawn, type ChildProcessWithoutNullStreams } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { createServer } from 'node:net';
import { createInterface } from 'node:readline';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const SAMPLE = 'prechecks.sacm.xmi';
const here = dirname(fileURLToPath(import.meta.url));
const binary = process.env.AF_MCP_BIN ?? resolve(here, '../../target/debug', process.platform === 'win32' ? 'af-mcp.exe' : 'af-mcp');
const shots = process.env.AF_WEBLINK_SHOTS;

test.skip(!existsSync(binary) && !process.env.CI, `no af-mcp at ${binary}: cargo build -p af-mcp`);

/** A port the system has just given and taken back: af-mcp's, for this test. */
function freePort(): Promise<number> {
  return new Promise((done, failed) => {
    const server = createServer();
    server.on('error', failed);
    server.listen(0, '127.0.0.1', () => {
      const address = server.address();
      server.close(() => (typeof address === 'object' && address ? done(address.port) : failed(new Error('no port'))));
    });
  });
}

/** A tool's answer, or its refusal's code and arguments. */
type Tooled = { refused: false; answer: Record<string, unknown> } | { refused: true; code: string; arguments: string[] };

/** af-mcp, launched as an agent's client launches it, and that client's side of MCP. */
class Agent {
  private next = 0;
  private waiting = new Map<number, (message: Record<string, unknown>) => void>();
  private constructor(
    private readonly child: ChildProcessWithoutNullStreams,
    private readonly instances: string,
  ) {
    // Its log, a line of JSON for each event, read and let go, so that a
    // full pipe never holds af-mcp up.
    child.stderr.resume();
    createInterface({ input: child.stdout }).on('line', (line) => {
      const message = JSON.parse(line) as Record<string, unknown>;
      const id = message.id as number | undefined;
      if (id !== undefined) this.waiting.get(id)?.(message);
    });
  }

  static async start(port: number, origins: string[]): Promise<Agent> {
    const args = ['--web-port', String(port), ...origins.flatMap((origin) => ['--web-origin', origin])];
    // A folder of instance records of its own, empty: af-mcp never finds a
    // desktop application of the user's running with Agents (MCP) on.
    const instances = mkdtempSync(join(tmpdir(), 'af-weblink-instances-'));
    const agent = new Agent(spawn(binary, args, { stdio: 'pipe', env: { ...process.env, ASSURANCE_FORGE_INSTANCES: instances } }), instances);
    await agent.send('initialize', {
      protocolVersion: '2025-11-25',
      capabilities: {},
      clientInfo: { name: 'e2e-agent', title: 'Scripted agent', version: '1.0.0' },
    });
    agent.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' })}\n`);
    return agent;
  }

  send(method: string, params: unknown): Promise<Record<string, unknown>> {
    this.next += 1;
    const id = this.next;
    return new Promise((done) => {
      this.waiting.set(id, done);
      this.child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }

  async tool(name: string, args: Record<string, unknown> = {}): Promise<Tooled> {
    const message = await this.send('tools/call', { name, arguments: args });
    const result = message.result as { isError?: boolean; structuredContent?: Record<string, unknown>; content: { text: string }[] };
    if (result.isError) {
      const said = JSON.parse(result.content[0].text) as { code: string; arguments: string[] };
      return { refused: true, code: said.code, arguments: said.arguments };
    }
    return { refused: false, answer: result.structuredContent ?? {} };
  }

  async answered(name: string, args: Record<string, unknown> = {}): Promise<Record<string, unknown>> {
    const tooled = await this.tool(name, args);
    if (tooled.refused) throw new Error(`${name} refused: ${tooled.code} ${tooled.arguments.join(' ')}`);
    return tooled.answer;
  }

  async refused(name: string, args: Record<string, unknown> = {}): Promise<{ code: string; arguments: string[] }> {
    const tooled = await this.tool(name, args);
    if (!tooled.refused) throw new Error(`${name} answered: ${JSON.stringify(tooled.answer)}`);
    return tooled;
  }

  stop() {
    this.child.kill();
    rmSync(this.instances, { recursive: true, force: true });
  }
}

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, port: number, settings = '&lang=en&theme=light') {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${SAMPLE}${settings}&agentsPort=${port}`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function agentsDialog(page: Page, title = 'Agents (MCP)', view = 'View', item = 'Agents (MCP)…') {
  await page.getByRole('menuitem', { name: view, exact: true }).click();
  await page.getByRole('menu', { name: view }).getByRole('menuitem', { name: item }).click();
  return page.getByRole('dialog', { name: title });
}

/** Agents (MCP) turned on or off: the box follows once the core has the setting, a moment later. */
async function turn(dialog: Locator, on: boolean) {
  const box = dialog.getByRole('checkbox');
  await box.click();
  await (on ? expect(box).toBeChecked() : expect(box).not.toBeChecked());
}

/** The code the dialog shows, as the user reads it out. */
const shownCode = async (page: Page) => (await page.getByTestId('agents-pairing-code').textContent()) ?? '';

async function shot(page: Page, name: string) {
  if (!shots) return;
  mkdirSync(shots, { recursive: true });
  await page.screenshot({ path: join(shots, `${name}.png`) });
}

let agent: Agent | null = null;
test.afterEach(() => {
  agent?.stop();
  agent = null;
});

test('an agent pairs with the page, reads once the user lets it, and what it files arrives as it is filed', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  // Nothing listens, nothing is dialled, before the user turns it on.
  const dialled: string[] = [];
  page.on('websocket', (socket) => dialled.push(socket.url()));
  await opened(page, port);
  const dialog = await agentsDialog(page);
  await expect(dialog.getByRole('checkbox')).not.toBeChecked();
  await expect(dialog.getByTestId('agents-state')).toHaveText('');
  await expect(dialog.getByTestId('agents-pairing')).toHaveCount(0);
  await shot(page, 'off-light-en');
  expect(dialled).toEqual([]);
  await turn(dialog, true);
  await expect(dialog.getByTestId('agents-pairing-code')).toHaveText(/^[0-9A-HJKMNP-TV-Z]{4}(-[0-9A-HJKMNP-TV-Z]{4}){5}-[0-9A-HJKMNP-TV-Z]{2}$/);
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: waiting for your agent to pair with this code.');
  await expect.poll(() => dialled[0]).toBe(`ws://127.0.0.1:${port}/`);
  await shot(page, 'code-light-en');

  // The user gives the agent the code; it pairs, and the page is connected.
  const paired = await agent.answered('pair', { code: await shownCode(page) });
  expect(paired).toEqual({ page: 'connected', port });
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: paired with your agent’s af-mcp.');
  await shot(page, 'paired-light-en');
  await dialog.getByTestId('agents-close').click();

  // The page answers; it names the case only once the user lets the agent read.
  const status = await agent.answered('status');
  expect(status).toMatchObject({ mode: 'application', case_open: true, web: 'connected' });
  expect(status.case ?? null).toBeNull();
  const read = await agent.refused('case_overview');
  expect(read.code).toBe('AF-MCP-004');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText(`Allow Scripted agent to read ${SAMPLE}?`);
  await shot(page, 'asked-light-en');
  await question.getByRole('button', { name: 'For this session' }).click();
  await expect(question).toHaveCount(0);
  expect(await agent.answered('outcome', { request: read.arguments[0] })).toMatchObject({ outcome: 'allowed' });
  const overview = await agent.answered('case_overview');
  expect(overview.of).toMatchObject({ case: SAMPLE, mode: 'application' });

  // Filing is asked apart; what is filed arrives at once.
  const packet = await agent.answered('review_packet', { node: 'G3' });
  const pass = (packet.packet as { passes: { id: string; guideline_ids: string[] }[] }).passes[0];
  const finding = { packet: packet.packet_ref, pass: pass.id, guidelines: [pass.guideline_ids[0]], problem: 'Vague.' };
  const filing = await agent.refused('file_finding', finding);
  expect(filing.code).toBe('AF-MCP-009');
  await expect(question).toContainText('Allow Scripted agent to file findings and proposals in this review?');
  await question.getByRole('button', { name: 'For this session' }).click();
  expect(await agent.answered('file_finding', finding)).toMatchObject({ finding: 'F1' });
  await expect(page.getByTestId('status')).toHaveText('Scripted agent filed F1 on Goal G3');
  await shot(page, 'filed-light-en');

  // Listed, with what it may do; nothing it filed is accepted or applied.
  const again = await agentsDialog(page);
  const listed = again.getByTestId('agents-client');
  await expect(listed).toHaveAttribute('data-client', 'e2e-agent');
  await expect(listed).toContainText('may read the case · may file');
  await shot(page, 'connected-list-light-en');
  expect((await hook(page))?.revision).toBe(1);
});

/** Paired, with Agents (MCP) on, and the dialog closed: the agent asks next. */
async function paired(page: Page, port: number, settings?: string, names?: [string, string, string]) {
  await opened(page, port, settings);
  const dialog = await agentsDialog(page, ...(names ?? []));
  await turn(dialog, true);
  await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
  expect(await agent!.answered('pair', { code: await shownCode(page) })).toEqual({ page: 'connected', port });
  await dialog.getByTestId('agents-close').click();
}

test('Always for this client withdrawn in Agents (MCP) asks the agent again at its next filing (#1280)', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  await paired(page, port);
  const read = await agent.refused('case_overview');
  const question = page.getByRole('alertdialog');
  await question.getByRole('button', { name: 'While this case is open' }).click();
  expect(await agent.answered('outcome', { request: read.arguments[0] })).toMatchObject({ outcome: 'allowed' });
  const packet = await agent.answered('review_packet', { node: 'G3' });
  const pass = (packet.packet as { passes: { id: string; guideline_ids: string[] }[] }).passes[0];
  const finding = { packet: packet.packet_ref, pass: pass.id, guidelines: [pass.guideline_ids[0]], problem: 'Vague.' };
  expect((await agent.refused('file_finding', finding)).code).toBe('AF-MCP-009');
  await question.getByRole('button', { name: 'Always for this client' }).click();
  expect(await agent.answered('file_finding', finding)).toMatchObject({ finding: 'F1' });
  // Withdrawn where the client is listed; reading stays.
  const dialog = await agentsDialog(page);
  const client = dialog.getByTestId('agents-client');
  await expect(client).toContainText('may read the case · may always file');
  await shot(page, 'always-light-en');
  await dialog.getByRole('button', { name: 'Ask before filing: Scripted agent' }).click();
  await expect(dialog.getByTestId('agents-always')).toHaveCount(0);
  await expect(client).toContainText('may read the case · may not file');
  await shot(page, 'always-withdrawn-light-en');
  await dialog.getByTestId('agents-close').click();
  // Its next filing is asked again, and nothing is filed until the user answers.
  const again = await agent.refused('file_finding', finding);
  expect(again.code).toBe('AF-MCP-009');
  await expect(question).toContainText('Allow Scripted agent to file findings and proposals in this review?');
  await question.getByRole('button', { name: 'Not now' }).click();
  expect((await agent.refused('file_finding', finding)).code).toBe('AF-MCP-005');
  await agent.answered('case_overview');
  expect(await page.evaluate(() => JSON.parse(localStorage.getItem('assurance-forge.agents.v1') ?? 'null'))).toEqual({ on: true, always: [] });
});

test('reading the case alone never shows the library: its patterns are not listed and a key is refused (TP15, #900)', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  await paired(page, port);
  const asked = await agent.refused('patterns');
  expect(asked.code).toBe('AF-MCP-004');
  // The question asks apart, unticked, whether to include the library;
  // what it sends is behind its (?).
  const question = page.getByRole('alertdialog');
  const library = question.getByRole('checkbox', { name: 'Include my pattern library' });
  await expect(library).not.toBeChecked();
  await shot(page, 'consent-en');
  const tip = question.getByRole('button', { name: 'About including your pattern library' });
  await tip.click();
  await expect(page.getByText('goes to Scripted agent and its model provider', { exact: false })).toBeVisible();
  await shot(page, 'consent-tip-en');
  await tip.click();
  await expect(question).toBeVisible();
  await question.getByRole('button', { name: 'For this session' }).click();
  expect(await agent.answered('outcome', { request: asked.arguments[0] })).toMatchObject({ outcome: 'allowed' });
  // The case is read; the library the page holds is not listed.
  const patterns = await agent.answered('patterns');
  expect(patterns.of).toMatchObject({ mode: 'application' });
  expect(patterns.library).toBeUndefined();
  // A key is refused as not shared, whatever it names.
  const key = 'shipped/argument-over-each-item.sacm@000000000000';
  expect(await agent.refused('pattern', { library: key })).toMatchObject({ code: 'AF-MCP-026', arguments: [key] });
  // The Agents dialog shows no library for the client.
  const dialog = await agentsDialog(page);
  await expect(dialog.getByTestId('agents-client')).toHaveCount(1);
  await expect(dialog.getByTestId('agents-client-library')).toHaveCount(0);
  await expect(dialog.getByTestId('agents-client-library-stop')).toHaveCount(0);
});

test('with the library included, an agent reads it by key without the tab shown, until the user stops it (TP15, #900)', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  await paired(page, port);
  // Read once the user lets the agent read the case, and includes the library.
  const asked = await agent.refused('patterns');
  expect(asked.code).toBe('AF-MCP-004');
  const question = page.getByRole('alertdialog');
  await question.getByRole('checkbox', { name: 'Include my pattern library' }).check();
  await shot(page, 'consent-ticked-en');
  await question.getByRole('button', { name: 'For this session' }).click();
  expect(await agent.answered('outcome', { request: asked.arguments[0] })).toMatchObject({ outcome: 'allowed' });
  // The Patterns tab was never shown: the page read the library as it started.
  // Keyed by source, name and a digest of the text.
  await expect
    .poll(async () => ((await agent!.answered('patterns')).library as { library: string }[] | undefined)?.map((each) => each.library))
    .toEqual([expect.stringMatching(/^shipped\/argument-over-each-item\.sacm@[0-9a-f]{12}$/)]);
  const patterns = await agent.answered('patterns');
  const key = (patterns.library as { library: string }[])[0].library;
  expect(patterns.library).toEqual([
    expect.objectContaining({ library: key, source: 'shipped', identifier: 'argument-over-each-item', version: '1.0', name: 'Argument over each item' }),
  ]);
  // Read by its key, with the file's text, which usePattern carries.
  const read = await agent.answered('pattern', { library: key });
  expect(read).toMatchObject({ library: key, top: expect.any(String) });
  expect(read.text).toContain('assuranceForge.pattern.identifier');
  expect(JSON.stringify(patterns)).not.toMatch(/[A-Za-z]:[\\/]|\/src\/patterns/);
  // The Agents dialog shows the client may read the library; the user stops
  // it there, and the case is still read.
  const dialog = await agentsDialog(page);
  const client = dialog.getByTestId('agents-client');
  await expect(client.getByTestId('agents-client-library')).toHaveText('· may read your pattern library');
  await shot(page, 'agents-library-en');
  await client.getByTestId('agents-client-library-stop').click();
  await expect(client.getByTestId('agents-client-library')).toHaveCount(0);
  await expect(client.getByTestId('agents-client-library-stop')).toHaveCount(0);
  expect((await agent.answered('patterns')).library).toBeUndefined();
  expect(await agent.refused('pattern', { library: key })).toMatchObject({ code: 'AF-MCP-026', arguments: [key] });
  await agent.answered('case_overview');
  // Nothing an agent reads changes the case.
  expect((await hook(page))?.revision).toBe(1);
});

test('the library choice in Japanese', async ({ page, baseURL }) => {
  test.skip(!shots, 'screenshots only');
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  await paired(page, port, '&lang=ja&theme=light', ['エージェント (MCP)', '表示', 'エージェント (MCP)…']);
  await agent.refused('patterns');
  const question = page.getByRole('alertdialog');
  await expect(question.getByRole('checkbox', { name: 'パターンライブラリも含める' })).not.toBeChecked();
  await shot(page, 'consent-ja');
  const tip = question.getByRole('button', { name: 'パターンライブラリを含めることについて' });
  await tip.click();
  await shot(page, 'consent-tip-ja');
  await tip.click();
  await question.getByRole('checkbox', { name: 'パターンライブラリも含める' }).check();
  await shot(page, 'consent-ticked-ja');
  await question.getByTestId('agent-ask-once').click();
  await agent.answered('case_overview');
  const dialog = await agentsDialog(page, 'エージェント (MCP)', '表示', 'エージェント (MCP)…');
  await expect(dialog.getByTestId('agents-client-library')).toBeVisible();
  await shot(page, 'agents-library-ja');
});

test('in a narrow dialog the code breaks only after a dash, and stays inside it (#920)', async ({ page }) => {
  // Digits after each dash: no browser breaks there by itself (UAX #14 keeps a hyphen with a number).
  await page.addInitScript(() => sessionStorage.setItem('assurance-forge.agents.pairing.v1', '12345678901234567890123456'));
  await opened(page, await freePort());
  await page.setViewportSize({ width: 320, height: 640 });
  const dialog = await agentsDialog(page);
  await turn(dialog, true);
  const code = dialog.getByTestId('agents-pairing-code');
  await expect(code).toHaveText('1234-5678-9012-3456-7890-1234-56');
  const laid = await code.evaluate((element) => {
    // The lines a node's text is laid on: the distinct tops of its characters.
    const lines = (node: Node) => {
      const tops = new Set<number>();
      const walker = document.createTreeWalker(node, NodeFilter.SHOW_TEXT);
      for (let text = walker.nextNode(); text; text = walker.nextNode()) {
        for (let at = 0; at < text.textContent!.length; at++) {
          const range = document.createRange();
          range.setStart(text, at);
          range.setEnd(text, at + 1);
          tops.add(Math.round(range.getBoundingClientRect().top));
        }
      }
      return tops.size;
    };
    const box = element.getBoundingClientRect();
    const around = element.closest('[role="dialog"]')!.getBoundingClientRect();
    return {
      rows: [...element.querySelectorAll('.af-agents-code-group')].map(lines),
      inside: box.left >= around.left && box.right <= around.right,
      lines: lines(element),
    };
  });
  expect(laid.rows).toEqual([1, 1, 1, 1, 1, 1, 1]);
  expect(laid.inside).toBe(true);
  expect(laid.lines).toBeGreaterThan(1);
  // On one line where it fits; where it wraps, in two halves, four groups and three, never leaving the last group alone.
  for (const width of [320, 360, 400, 440, 480, 520]) {
    await page.setViewportSize({ width, height: 640 });
    const firsts = await code.evaluate((element) => {
      const top = (group: Element) => Math.round(group.getBoundingClientRect().top);
      const groups = [...element.querySelectorAll('.af-agents-code-group')];
      return groups.filter((group) => top(group) === top(groups[0])).length;
    });
    expect([4, 7], `at ${width}`).toContain(firsts);
  }
});

test('one, two or three clicks on the code select it whole, to copy by hand (#920)', async ({ page }) => {
  await page.addInitScript(() => sessionStorage.setItem('assurance-forge.agents.pairing.v1', 'K7QM4TXD9PWRH2FB3NCE6V8GJA'));
  await opened(page, await freePort());
  const dialog = await agentsDialog(page);
  await turn(dialog, true);
  const code = dialog.getByTestId('agents-pairing-code');
  for (const clickCount of [1, 2, 3]) {
    await page.evaluate(() => getSelection()?.removeAllRanges());
    await code.click({ clickCount });
    expect(await page.evaluate(() => getSelection()?.toString().trim()), `${clickCount} click(s)`).toBe('K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA');
  }
});

test('the page dials while on, and stops when turned off', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  const dialled: string[] = [];
  page.on('websocket', (socket) => dialled.push(socket.url()));
  await opened(page, port);
  const dialog = await agentsDialog(page);
  await turn(dialog, true);
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: waiting for your agent to pair with this code.');
  expect(await agent.answered('pair', { code: await shownCode(page) })).toMatchObject({ page: 'connected' });
  await turn(dialog, false);
  await expect(dialog.getByTestId('agents-pairing')).toHaveCount(0);
  // The page gone, af-mcp is back on its own: nothing open, the code it holds waiting.
  await expect.poll(async () => (await agent!.answered('status')).mode).toBe('none');
  const count = dialled.length;
  await page.waitForTimeout(2500);
  expect(dialled.length).toBe(count);
});

test('a page of an origin af-mcp does not let in is never paired', async ({ page }) => {
  const port = await freePort();
  // No --web-origin: only the deployed sites, and in a debug build the
  // development server (WL3); the preview's origin is neither.
  agent = await Agent.start(port, []);
  await opened(page, port);
  const dialog = await agentsDialog(page);
  await turn(dialog, true);
  expect(await agent.answered('pair', { code: await shownCode(page) })).toMatchObject({ page: 'waiting' });
  await expect(dialog.getByTestId('agents-state')).toHaveText('On: waiting for your agent to pair with this code.');
  expect((await agent.answered('status')).mode).toBe('none');
});

test('a code the page did not show is refused by the page', async ({ page, baseURL }) => {
  const port = await freePort();
  agent = await Agent.start(port, [new URL(baseURL!).origin]);
  await opened(page, port);
  const dialog = await agentsDialog(page);
  await turn(dialog, true);
  const code = await shownCode(page);
  const other = `${code.startsWith('0') ? '1' : '0'}${code.slice(1)}`;
  expect(await agent.answered('pair', { code: other })).toMatchObject({ page: 'waiting' });
  await expect(dialog.getByTestId('agents-state')).toHaveText('Your agent was given another code: give it this one again.');
  await shot(page, 'mismatch-light-en');
  expect((await agent.answered('status')).mode).toBe('none');
});

test('the dialog in Japanese and in the dark theme', async ({ page, baseURL }) => {
  test.skip(!shots, 'screenshots only');
  for (const [theme, language] of [
    ['dark', 'en'],
    ['light', 'ja'],
    ['dark', 'ja'],
  ] as const) {
    const port = await freePort();
    agent = await Agent.start(port, [new URL(baseURL!).origin]);
    await opened(page, port, `&lang=${language}&theme=${theme}`);
    const japanese = language === 'ja';
    const dialog = await agentsDialog(page, japanese ? 'エージェント (MCP)' : 'Agents (MCP)', japanese ? '表示' : 'View', japanese ? 'エージェント (MCP)…' : 'Agents (MCP)…');
    await shot(page, `off-${theme}-${language}`);
    await turn(dialog, true);
    await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
    await shot(page, `code-${theme}-${language}`);
    await agent.answered('pair', { code: await shownCode(page) });
    await expect(dialog.getByTestId('agents-state')).toHaveAttribute('data-pairing', 'connected');
    await shot(page, `paired-${theme}-${language}`);
    agent.stop();
    agent = null;
    // The next round starts afresh.
    await page.evaluate(() => {
      localStorage.clear();
      sessionStorage.clear();
    });
  }
});
