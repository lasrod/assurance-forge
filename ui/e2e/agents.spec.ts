// Agents over MCP in the interface (milestone 5, step 2; DL5 to DL10, DL15, DL19):
// the setting, off until the user turns it on and kept per user; the
// questions before an agent reads or files, Escape being Not now; what an
// agent files said in the status bar; the agents that called listed. A
// build for the tests stands a link in with `?agents=fake`, which asks and
// files as af-mcp would through either shell's link; the browser's own link
// to a real af-mcp is web-agents.spec.ts's (step 3).

import { expect, test, type Page } from '@playwright/test';
import { agentsBox, openAgentsDialog } from '../scripts/agents-dialog.mjs';
import { toggletipSaid } from './patterns';
import { listenToStatus, statusHeard, statusSaid } from './status-said';
import { wait } from './waits';
import { reviewRow } from './reviewRow';

const SAMPLE = 'prechecks.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);

async function opened(page: Page, language = 'en', sample = SAMPLE) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&lang=${language}&agents=fake`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
}

async function viewMenu(page: Page, item: string) {
  // Agents… is in Review (#1453, MB3).
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menu', { name: 'Review' }).getByRole('menuitem', { name: item }).click();
}

type Need = 'read' | 'file' | 'save' | 'citedFiles';
const ask = (page: Page, client: string, need: Need) =>
  page.evaluate(([name, wanted]) => window.__assuranceForgeAgents!.ask(name, wanted as Need), [client, need]);
const answered = (page: Page, id: string) => page.evaluate((asked) => window.__assuranceForgeAgents!.answered(asked), id);
const setting = (page: Page) => page.evaluate(() => window.__assuranceForgeAgents!.setting());
/** DATUM's notice (decision 0033): a region named for agents while it is open. */
const agentNotice = (page: Page, name = 'Agent notice') => page.getByRole('region', { name });

test('the scripts that drive the desktop open the Agents dialog and turn agents on (#1922)', async ({ page }) => {
  await opened(page);
  const dialog = await openAgentsDialog(page);
  await agentsBox(dialog).click();
  await expect(agentsBox(dialog)).toBeChecked();
  expect(await setting(page)).toEqual({ on: true, always: [] });
});

test('agents kept off as their limit was not taken: said once the case is open and its message read, and by the checkbox (#1922)', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    window.__assuranceForgeAgentsCapRefused = true;
  });
  await listenToStatus(page);
  await opened(page);
  const why = 'Agents not turned on: Findings before I am asked could not be set.';
  const status = page.getByTestId('status');
  await expect(status).toHaveText('12 nodes, 11 edges');
  await expect(status).toHaveText(why, { timeout: wait(15_000) });
  await expect.poll(async () => (await statusHeard(page)).filter((said) => said.includes(why)).length).toBeGreaterThan(0);
  const dialog = await openAgentsDialog(page);
  await expect(agentsBox(dialog)).not.toBeChecked();
  await expect(agentsBox(dialog)).toHaveAccessibleDescription(why);
  // The limit taken, they are on, as the user has them.
  await page.evaluate(() => (window.__assuranceForgeAgentsCapRefused = false));
  const cap = dialog.getByTestId('agents-findings-cap-input');
  await cap.fill('7');
  await cap.press('Enter');
  await expect(agentsBox(dialog)).toBeChecked();
  await expect(agentsBox(dialog)).toHaveAccessibleDescription('');
  expect(await setting(page)).toEqual({ on: true, always: [] });
});

test('Agents (MCP) is off until the user turns it on, and is kept per user', async ({ page }) => {
  await opened(page);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  // What agents can do is behind a (?) by the checkbox (DAg1); the checkbox
  // says on or off, and the line under it nothing more (DAg3).
  const about = dialog.getByTestId('agents-tip');
  await about.getByRole('button', { name: 'About agents' }).click();
  await expect(await toggletipSaid(about)).toHaveText(
    'Agents you run yourself, such as Claude Code, can read this case and file findings. Each asks you first.',
  );
  await page.keyboard.press('Escape');
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole('checkbox', { name: 'Let my agents reach this case' })).not.toBeChecked();
  await expect(dialog.getByTestId('agents-state')).toHaveText('');
  await expect(dialog.getByTestId('agents-none')).toHaveText('No agent has called yet.');
  expect(await setting(page)).toEqual({ on: false, always: [] });
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).check();
  await expect(dialog.getByTestId('agents-state')).toHaveText('');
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
  await expect(question.getByTestId('agent-ask-text')).toHaveText('Claude Code sends what it reads to its own model.');
  // A case may carry text aimed at the agent (MF10): said where the user
  // decides whether its text reaches a model, as one sentence that stays on
  // screen, with a warning sign and, for a screen reader, its lead (UT10).
  const caution = question.getByTestId('agent-ask-caution');
  await expect(caution).toHaveText(
    'Warning: A case from someone else may mislead an agent, and Assurance Forge cannot control what the agent does with its own tools.',
  );
  await expect(caution).toBeVisible();
  await expect(caution.locator('svg')).toBeVisible();
  // The name is the agent's own: a warning sign by the title says so when pressed (DAA3).
  const nameTip = question.getByTestId('agent-ask-name-tip');
  await expect(question.getByRole('heading')).toHaveText('Allow Claude Code to read prechecks.sacm.xmi?');
  await expect(question).toHaveAccessibleName('Allow Claude Code to read prechecks.sacm.xmi?');
  await expect(await toggletipSaid(nameTip)).toHaveText('');
  await nameTip.getByRole('button', { name: 'Warning about the name Claude Code' }).click();
  await expect(await toggletipSaid(nameTip)).toHaveText('Warning: The agent names itself.');
  await page.keyboard.press('Escape');
  await expect(question).toBeVisible();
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

// A pattern file names itself "the pattern" where the dialogs name the file open (#848).
test('in a pattern file, the agents dialogs say the pattern', async ({ page }) => {
  await opened(page, 'en', 'pattern-file.sacm.xmi');
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog.getByRole('checkbox', { name: 'Let my agents reach this pattern' })).toBeVisible();
  const about = dialog.getByTestId('agents-tip');
  await about.getByRole('button', { name: 'About agents' }).click();
  await expect(await toggletipSaid(about)).toHaveText('Agents you run yourself, such as Claude Code, can read this pattern and file findings. Each asks you first.');
  await page.screenshot({ path: test.info().outputPath('pattern-agents-dialog.png') });
  await page.keyboard.press('Escape');
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);
  await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question.getByTestId('agent-ask-caution')).toHaveText(
    'Warning: A pattern from someone else may mislead an agent, and Assurance Forge cannot control what the agent does with its own tools.',
  );
  await expect(question.getByRole('button', { name: 'While this pattern is open' })).toBeVisible();
  await page.screenshot({ path: test.info().outputPath('pattern-agent-ask.png') });
});

test('filing is asked apart, and Always for this client is kept per user', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'file');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Allow Claude Code to file findings and proposals in this review?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText('A proposal changes the case only when you accept it.');
  // Said where reading is asked, not again for filing.
  await expect(question.getByTestId('agent-ask-caution')).toHaveCount(0);
  await question.getByRole('button', { name: 'Always for this client' }).click();
  expect(await answered(page, id)).toBe('always');
  // Kept: the next session hands it to the shell.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => setting(page)).toEqual({ on: false, always: ['Claude Code'] });
});

// #1280: Always for this client is withdrawn where the clients are listed,
// with no confirmation, and the withdrawal kept per user as Always was.
test('Always for this client is withdrawn in Agents (MCP), said, and kept per user', async ({ page }) => {
  await opened(page);
  await listenToStatus(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.request('Codex', 'review', null));
  await ask(page, 'Claude Code', 'file');
  await page.getByRole('alertdialog').getByRole('button', { name: 'Always for this client' }).click();
  await expect.poll(() => setting(page)).toEqual({ on: false, always: ['Claude Code'] });
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  const row = dialog.locator('[data-testid="agents-client"][data-client="Claude Code"]');
  await expect(row.getByTestId('agents-client-always')).toHaveText('may always file');
  // Listed among the standing grants, Codex not: it may not file.
  const kept = dialog.getByTestId('agents-always-client');
  await expect(kept).toHaveText([/^Claude Code\s*Ask before filing\s*$/]);
  await expect(row.getByRole('button', { name: /Ask before/ })).toHaveCount(0);
  const stop = dialog.getByRole('button', { name: 'Ask before filing: Claude Code' });
  await expect(stop).toHaveText('Ask before filing');
  await stop.click();
  await expect(dialog.getByTestId('agents-always')).toHaveCount(0);
  await expect(row).toContainText('may not file');
  // Focus on the clients' heading, not lost with the button and its list.
  await expect(dialog.getByRole('heading', { name: 'Agents that have called' })).toBeFocused();
  await expect(dialog.getByTestId('agents-said')).toHaveText('Claude Code will be asked before it files.');
  // Said once: the status line behind the dialog holds it quiet, as for a Copy (#1133).
  const withdrawn = 'Claude Code will be asked before it files.';
  await expect.poll(async () => (await statusSaid(page)).filter((each) => each.text.includes(withdrawn)).length).toBeGreaterThanOrEqual(2);
  expect((await statusHeard(page)).filter((text) => text.includes(withdrawn))).toEqual([withdrawn]);
  expect(await setting(page)).toEqual({ on: false, always: [] });
  // Kept: the next session hands the shell nobody always allowed.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => setting(page)).toEqual({ on: false, always: [] });
});

test('a client always allowed in an earlier session is listed and withdrawn with agents off', async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('af-e2e-seeded')) {
      localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: false, always: ['Claude Code', 'Codex'] }));
      sessionStorage.setItem('af-e2e-seeded', '1');
    }
  });
  await opened(page);
  await expect.poll(() => setting(page)).toEqual({ on: false, always: ['Claude Code', 'Codex'] });
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog.getByRole('checkbox', { name: 'Let my agents reach this case' })).not.toBeChecked();
  await expect(dialog.getByRole('heading', { name: 'Always allowed to file' })).toBeVisible();
  const kept = dialog.getByTestId('agents-always-client');
  await expect(kept).toHaveText([/^Claude Code\s*Ask before filing\s*$/, /^Codex\s*Ask before filing\s*$/]);
  await dialog.getByRole('button', { name: 'Ask before filing: Claude Code' }).click();
  await expect(kept).toHaveCount(1);
  // Focus on the entry now in its place, then on the heading once none is left.
  await expect(dialog.getByRole('button', { name: 'Ask before filing: Codex' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(dialog.getByTestId('agents-always')).toHaveCount(0);
  await expect(dialog.getByRole('heading', { name: 'Agents that have called' })).toBeFocused();
  await expect(dialog.getByTestId('agents-said')).toHaveText('Codex will be asked before it files.');
  expect(await setting(page)).toEqual({ on: false, always: [] });
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => setting(page)).toEqual({ on: false, always: [] });
});

/** The setting the page keeps in its storage. */
const keptSetting = (page: Page) => page.evaluate(() => JSON.parse(localStorage.getItem('assurance-forge.agents.v1') ?? 'null') as unknown);
/** Before the page loads: the setting kept, once per tab, Agents (MCP) off with `always` the clients always allowed. */
const seeded = (page: Page, always: string[]) =>
  page.addInitScript((names) => {
    if (!sessionStorage.getItem('af-e2e-seeded')) {
      localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: false, always: names }));
      sessionStorage.setItem('af-e2e-seeded', '1');
    }
  }, always);

// #1280, from the code review: the setting handed over again while a
// withdrawal is answered must not give the client back. The shell answers
// the withdrawal slowly, and the setting more slowly still.
test('turning agents on while Always is withdrawn does not give it back', async ({ page }) => {
  await seeded(page, ['Claude Code']);
  await opened(page);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await page.evaluate(() => {
    window.__assuranceForgeAgentsDelays = { withdrawAlways: 300, set: 600 };
  });
  await dialog.getByRole('button', { name: 'Ask before filing: Claude Code' }).click();
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect(dialog.getByRole('checkbox', { name: 'Let my agents reach this case' })).toBeChecked();
  await expect.poll(() => setting(page)).toEqual({ on: true, always: [] });
  await expect.poll(() => keptSetting(page)).toEqual({ on: true, always: [] });
  await expect(dialog.getByTestId('agents-always')).toHaveCount(0);
});

// #1280, from the code review: a withdrawal in one tab of the web
// application is withdrawn in another at once, and that tab never keeps the
// client again; one given there is not taken up here.
test('Always withdrawn in another tab is withdrawn here too, and not kept again', async ({ context }) => {
  const [first, second] = [await context.newPage(), await context.newPage()];
  for (const page of [first, second]) {
    await seeded(page, ['Claude Code', 'Codex']);
    await opened(page);
    await expect.poll(() => setting(page)).toEqual({ on: false, always: ['Claude Code', 'Codex'] });
  }
  await viewMenu(first, 'Agents…');
  await first.getByRole('dialog', { name: 'Agents (MCP)' }).getByRole('button', { name: 'Ask before filing: Claude Code' }).click();
  await expect.poll(() => keptSetting(first)).toEqual({ on: false, always: ['Codex'] });
  await expect.poll(() => setting(second)).toEqual({ on: false, always: ['Codex'] });
  // What the second tab keeps after is without it.
  await viewMenu(second, 'Agents…');
  const dialog = second.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog.getByTestId('agents-always-client')).toHaveText([/^Codex\s*Ask before filing\s*$/]);
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect.poll(() => keptSetting(second)).toEqual({ on: true, always: ['Codex'] });
});

// SG7 of the agent save plan (#1045, option 2): saving is asked apart, for
// this session or while the case is open, never always; Escape is Not now.
test('saving is asked apart, never for always, and Escape is Not now', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'save');
  const question = page.getByRole('alertdialog');
  await expect(question).toHaveAccessibleName('Allow Claude Code to save prechecks.sacm.xmi and its review?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText('It writes what you have accepted to the files on this computer.');
  // Said where reading is asked, not again for saving.
  await expect(question.getByTestId('agent-ask-caution')).toHaveCount(0);
  // Three answers, none of them Always (SG7).
  await expect(question.getByRole('button').filter({ hasText: /\S/ })).toHaveText(['Not now', 'While this case is open', 'For this session']);
  await page.screenshot({ path: test.info().outputPath('agent-ask-save.png') });
  await question.getByRole('button', { name: 'For this session' }).click();
  await expect(question).toHaveCount(0);
  expect(await answered(page, id)).toBe('once');
  // Nothing kept for the next session.
  await expect.poll(() => setting(page)).toEqual({ on: false, always: [] });
  const second = await ask(page, 'Claude Code', 'save');
  await page.getByRole('alertdialog').getByRole('button', { name: 'While this case is open' }).click();
  expect(await answered(page, second)).toBe('whileOpen');
  const third = await ask(page, 'Codex', 'save');
  await expect(page.getByRole('alertdialog')).toHaveAccessibleName('Allow Codex to save prechecks.sacm.xmi and its review?');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect(await answered(page, third)).toBe('notNow');
});

// #1151 (the user's decision of 13 December 2026, ASVS V2.4.1): an agent
// that filed a batch of findings on the case is stopped, and the user asked
// whether it may file another batch of the same size, the number set in
// Agents (MCP); two answers, Escape being Not now.
test('after a batch of findings the user is asked whether the agent may file more, the batch set in Agents (MCP)', async ({ page }) => {
  await opened(page);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  const field = dialog.getByRole('spinbutton', { name: 'Findings before I am asked' });
  await expect(field).toHaveValue('50');
  const about = dialog.getByTestId('agents-findings-cap-tip');
  await about.getByRole('button', { name: 'About Findings before I am asked' }).click();
  await expect(await toggletipSaid(about)).toHaveText(
    'After this many findings on a case, an agent is stopped until you let it file as many more.',
  );
  await page.keyboard.press('Escape');
  // Escape in the field puts the text back, and leaves the dialog open; a
  // second closes it (DATUM's quantity field).
  await field.fill('77');
  await field.press('Escape');
  await expect(dialog).toBeVisible();
  await expect(field).toHaveValue('50');
  await field.fill('20');
  await field.press('Enter');
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.findingsCap())).toBe(20);
  await page.screenshot({ path: test.info().outputPath('agents-findings-cap.png') });
  await dialog.getByTestId('agents-close').click();
  // Kept per user: the next session hands the shell the number kept.
  await page.reload();
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await expect.poll(() => page.evaluate(() => window.__assuranceForgeAgents!.findingsCap())).toBe(20);
  const id = await page.evaluate(() => window.__assuranceForgeAgents!.ask('claude-code', 'moreFindings', 'Claude Code', 20, 20));
  const question = page.getByRole('alertdialog');
  await expect(question).toHaveAccessibleName('Allow Claude Code to file 20 more findings?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText(
    'It has filed 20 findings on this case. They stay in the review; with Not now, it files no more until the case is reopened.',
  );
  await expect(question.getByRole('button').filter({ hasText: /\S/ })).toHaveText(['Not now', 'Allow 20 more']);
  await page.screenshot({ path: test.info().outputPath('agent-ask-more-findings.png') });
  await question.getByRole('button', { name: 'Allow 20 more' }).click();
  await expect(question).toHaveCount(0);
  expect(await answered(page, id)).toBe('once');
  const again = await page.evaluate(() => window.__assuranceForgeAgents!.ask('claude-code', 'moreFindings', 'Claude Code', 40, 20));
  await expect(page.getByRole('alertdialog').getByTestId('agent-ask-text')).toContainText('It has filed 40 findings');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect(await answered(page, again)).toBe('notNow');
});

// #1025 (the user's decision of 12 December 2026): reading the files the
// case cites is asked apart, like saving, never for always; Escape is Not now.
test('reading the files the case cites is asked apart, never for always, and Escape is Not now', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'citedFiles');
  const question = page.getByRole('alertdialog');
  await expect(question).toHaveAccessibleName('Allow Claude Code to read the files prechecks.sacm.xmi cites?');
  await expect(question.getByTestId('agent-ask-text')).toHaveText(
    'It reads them only in the folders it was allowed, and sends what it reads to its own model.',
  );
  await expect(question.getByTestId('agent-ask-caution')).toHaveCount(0);
  await expect(question.getByTestId('agent-ask-library')).toHaveCount(0);
  await expect(question.getByRole('button').filter({ hasText: /\S/ })).toHaveText(['Not now', 'While this case is open', 'For this session']);
  await page.screenshot({ path: test.info().outputPath('agent-ask-cited.png') });
  await question.getByRole('button', { name: 'For this session' }).click();
  await expect(question).toHaveCount(0);
  expect(await answered(page, id)).toBe('once');
  await expect.poll(() => setting(page)).toEqual({ on: false, always: [] });
  const second = await ask(page, 'Claude Code', 'citedFiles');
  await page.getByRole('alertdialog').getByRole('button', { name: 'While this case is open' }).click();
  expect(await answered(page, second)).toBe('whileOpen');
  const third = await ask(page, 'Codex', 'citedFiles');
  await expect(page.getByRole('alertdialog')).toHaveAccessibleName('Allow Codex to read the files prechecks.sacm.xmi cites?');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect(await answered(page, third)).toBe('notNow');
});

// #1113: the warning by the title is not the start of the question's
// description, which is its sentences, never a control or a (?) in it.
test('a question is described by its sentences alone, not by the warning by its title nor its checkbox (#1113)', async ({ page }) => {
  await opened(page);
  await ask(page, 'Claude Code', 'citedFiles');
  const cited = page.getByRole('alertdialog');
  await expect(cited.getByTestId('agent-ask-name-tip').getByRole('button', { name: 'Warning about the name Claude Code' })).toBeVisible();
  await expect(cited).toHaveAccessibleDescription('It reads them only in the folders it was allowed, and sends what it reads to its own model.');
  await page.keyboard.press('Escape');
  await expect(cited).toHaveCount(0);
  // The read question: its sentence and the caution, and not the library's checkbox or its (?).
  await ask(page, 'Claude Code', 'read');
  const read = page.getByRole('alertdialog');
  await expect(read.getByRole('checkbox', { name: 'Include my pattern library' })).toBeVisible();
  await expect(read).toHaveAccessibleDescription(
    'Claude Code sends what it reads to its own model. Warning: A case from someone else may mislead an agent, and Assurance Forge cannot control what the agent does with its own tools.',
  );
  await page.keyboard.press('Escape');
  await expect(read).toHaveCount(0);
  // A client that gives no name has no warning by the title: its question is described by its sentences too.
  await ask(page, '', 'read');
  const unnamed = page.getByRole('alertdialog');
  await expect(unnamed.getByTestId('agent-ask-name-tip')).toHaveCount(0);
  await expect(unnamed.getByRole('checkbox', { name: 'Include my pattern library' })).toBeVisible();
  await expect(unnamed).toHaveAccessibleDescription(/^\S.* cannot control what the agent does with its own tools\.$/);
});

// Found by the accessibility audit of #1025: a question waiting behind the
// one answered opens as a dialog of its own, the focus on it and not on the
// button pressed, so a second Enter grants nothing unread.
test('a question waiting behind the one answered is opened anew, and a second Enter grants nothing', async ({ page }) => {
  await opened(page);
  const read = await ask(page, 'Claude Code', 'read');
  const cited = await ask(page, 'Claude Code', 'citedFiles');
  const question = page.getByRole('alertdialog');
  await expect(question).toHaveAccessibleName('Allow Claude Code to read prechecks.sacm.xmi?');
  await question.getByRole('button', { name: 'For this session' }).focus();
  await page.keyboard.press('Enter');
  await expect(question).toHaveAccessibleName('Allow Claude Code to read the files prechecks.sacm.xmi cites?');
  await expect(question.getByRole('button', { name: 'For this session' })).not.toBeFocused();
  await page.keyboard.press('Enter');
  expect(await answered(page, read)).toBe('once');
  expect(await answered(page, cited)).toBeNull();
  await expect(question).toBeVisible();
  await page.keyboard.press('Escape');
  expect(await answered(page, cited)).toBe('notNow');
});

// #1735: each session has its own question, the next looking as the last did
// and its buttons in the same place.
test('a double click lets in one session, and the other is asked for as another', async ({ page }) => {
  await opened(page);
  const first = await ask(page, 'Claude Code', 'read');
  const second = await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('2 sessions of Claude Code are asking.');
  const box = (await question.getByRole('button', { name: 'For this session' }).boundingBox())!;
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2];
  await page.mouse.click(x, y);
  await expect(question).toContainText('Another session of Claude Code is asking.');
  // The second click of a double click, after the next question took the last one's place.
  await page.mouse.down({ clickCount: 2 });
  await page.mouse.up({ clickCount: 2 });
  expect(await answered(page, first)).toBe('once');
  expect(await answered(page, second)).toBeNull();
  await expect(question).toBeVisible();
  await question.getByRole('button', { name: 'For this session' }).click();
  expect(await answered(page, second)).toBe('once');
  await expect(question).toHaveCount(0);
});

test('what an agent saves is said in the status bar', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  const saved = (what: { client: string; case: string | null; review: string | null }) =>
    page.evaluate((said) => window.__assuranceForgeAgents!.saved(said), what);
  await saved({ client: 'Claude Code', case: 'prechecks.sacm.xmi', review: 'prechecks.review.json' });
  await expect(page.getByTestId('status')).toHaveText('Claude Code saved prechecks.sacm.xmi and its review.');
  await saved({ client: 'Claude Code', case: 'prechecks.sacm.xmi', review: null });
  await expect(page.getByTestId('status')).toHaveText('Claude Code saved prechecks.sacm.xmi.');
  await saved({ client: 'Claude Code', case: null, review: 'prechecks.review.json' });
  await expect(page.getByTestId('status')).toHaveText('Claude Code saved the review to prechecks.review.json.');
});

// An agent allowed while the case is open may save while the user has a
// dialog open, which hides the status line (WCAG 4.1.3, #1061).
test('what an agent saves while a dialog is open is heard', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await listenToStatus(page);
  await viewMenu(page, 'Agents…');
  await expect(page.getByRole('dialog', { name: 'Agents (MCP)' })).toBeVisible();
  await page.evaluate(() =>
    window.__assuranceForgeAgents!.saved({ client: 'Claude Code', case: 'prechecks.sacm.xmi', review: 'prechecks.review.json' }),
  );
  await expect.poll(() => statusHeard(page)).toContain('Claude Code saved prechecks.sacm.xmi and its review.');
});

// What an agent files or saves is news beside the user's last edit, not in
// its place: the status line keeps that edit's words and its Undo, which
// keeps the focus and still undoes it (#1075).
test('what an agent files or saves leaves the Undo of the user’s last edit', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  const statement = page.getByTestId('element-statement');
  const before = await statement.inputValue();
  await statement.fill('The driver is warned within 1 s.');
  await page.locator('.af-canvas-host').focus();
  await expect.poll(async () => (await hook(page))?.revision).toBe(2);
  const undo = page.getByTestId('status-undo');
  await expect(undo).toBeVisible();
  const edited = (await page.getByTestId('status').textContent()) ?? '';
  expect(edited).not.toBe('');
  await undo.focus();

  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' }));
  await expect(page.getByTestId('status')).toHaveText(`Claude Code filed F1 on Goal G3 · ${edited}`);
  await expect(undo).toBeFocused();
  // The news is what is said; the edit's words, said when it was made,
  // describe its Undo.
  await expect(page.getByTestId('status-edit')).toHaveAttribute('aria-hidden', 'true');
  await expect(undo).toHaveAccessibleDescription(edited);
  await page.evaluate(() => window.__assuranceForgeAgents!.saved({ client: 'Claude Code', case: 'prechecks.sacm.xmi', review: null }));
  await expect(page.getByTestId('status')).toHaveText(`Claude Code saved prechecks.sacm.xmi · ${edited}`);
  await expect(undo).toBeFocused();
  await expect(undo).toHaveAccessibleDescription(edited);

  // Enter on it undoes the user's edit.
  await page.keyboard.press('Enter');
  await expect.poll(async () => (await hook(page))?.revision).toBe(3);
  await expect(statement).toHaveValue(before);
  await expect(undo).toHaveCount(0);
  // After a message of no edit, the agent's news stands alone.
  await page.evaluate(() => window.__assuranceForgeAgents!.saved({ client: 'Claude Code', case: 'prechecks.sacm.xmi', review: null }));
  await expect(page.getByTestId('status')).toHaveText('Claude Code saved prechecks.sacm.xmi.');
  await expect(undo).toHaveCount(0);
});

test('a prior finding an agent cites is said as cited, not filed (MF18)', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'citation', id: 'F1', node: 'G3' }));
  await expect(page.getByTestId('status')).toHaveText('Claude Code cited F1 on Goal G3 again');
  // Nothing new waits on the user: no notice asks to view it.
  await expect(agentNotice(page)).toHaveCount(0);
});

test('what an agent files is said, and the agent is named on the agents button and listed', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await page.evaluate(() => {
    window.__assuranceForgeAgents!.request('Claude Code', 'review_packet', null);
    window.__assuranceForgeAgents!.request('Claude Code', 'file_finding', 'AF-MCP-009');
    window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' });
  });
  await expect(page.getByTestId('status')).toHaveText('Claude Code filed F1 on Goal G3');
  const connected = page.getByTestId('agents-button');
  await expect(connected).toHaveText('Agent: Claude Code');
  await connected.click();
  const listed = page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-client');
  await expect(listed).toHaveAttribute('data-client', 'Claude Code');
  await expect(listed).toContainText('may not read the case · may not file');
  // The latest first; a refusal with its code; never the case's text.
  await expect(listed.locator('li').first()).toContainText('file_finding');
  await expect(listed.locator('li').first()).toContainText('refused (AF-MCP-009)');
  await expect(listed.locator('li').nth(1)).toContainText('review_packet');
});

/** Makes P1 on G3 by hand and closes it: a proposal in the review for an agent's filing to name. */
async function keptProposal(page: Page) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByTestId('element-statement').fill('Unintended braking is detected within 50 ms.');
  await page.locator('.af-canvas-host').focus();
  await expect(page.getByTestId('proposal-commands')).toHaveText('Changes: 1');
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
}

test('a proposal an agent files is announced, and View chooses it in the Review tab, previewing it', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptProposal(page);
  // The Review tab counts what waits on the user: the undecided proposal too.
  await expect(page.getByRole('tab', { name: 'Review (1)' }).or(page.locator('.datum-rail').getByRole('button', { name: 'Review (1)' })).first()).toBeAttached();
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG1( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G1');
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'proposal', id: 'P1', node: null }));
  const notice = agentNotice(page);
  await expect(notice).toHaveText(/Claude Code proposed P1 for you to review\. View it now\?/);
  await expect(page.getByTestId('status')).toHaveText('Claude Code proposed P1');
  await notice.getByRole('button', { name: 'View' }).click();
  await expect(notice).toHaveCount(0);
  const panel = page.getByTestId('review-panel');
  await expect(panel).toBeVisible();
  await expect(panel.getByTestId('review-proposal')).toContainText('P1');
  // Chosen, it is previewed, as any proposal chosen in the tab (RT9), and its
  // node selected; an agent goes on filing against the case meanwhile (AU5).
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
});

/** Files F1 on G3 by hand, citing CL.1: a finding in the review for an agent's filing to name. */
async function keptFinding(page: Page) {
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-file').click();
  await page.getByTestId('finding-search').fill('CL.1');
  await page.getByTestId('finding-picker').getByRole('radio', { name: /^CL\.1 / }).check({ force: true });
  await page.getByTestId('finding-problem').fill('“Mitigated” says nothing of how far.');
  await page.getByTestId('finding-file').click();
  await expect(page.getByTestId('finding-dialog')).toHaveCount(0);
}

test('what an agent files while the user previews a proposal is announced, and View goes back to the case to show it', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptFinding(page);
  // The user previews a proposal of their own (AU5: an agent files on
  // against the case meanwhile).
  await page.getByTestId('element-review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' }));
  const notice = agentNotice(page);
  await expect(notice).toHaveText(/Claude Code filed F1 on Goal G3\. View it now\?/);
  await notice.getByRole('button', { name: 'View' }).click();
  await expect(notice).toHaveCount(0);
  await expect(page.getByTestId('review-finding')).toContainText('F1');
  // A finding chosen is of the case: the preview is closed, and the
  // finding's actions are in the bar (RT9).
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await expect(page.getByTestId('review-resolve-start')).toBeVisible();
});

test('several filings make one notice, and Not now dismisses it', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptFinding(page);
  await keptProposal(page);
  await page.evaluate(() => {
    window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' });
    window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'mark', id: null, node: 'G3' });
    window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'proposal', id: 'P1', node: null });
  });
  const notice = agentNotice(page);
  await expect(notice).toHaveText(/Claude Code filed 2 new items in the review\. View them now\?/);
  await notice.getByRole('button', { name: 'Not now' }).click();
  await expect(notice).toHaveCount(0);
});

test('a filing the review does not hold, or that the user has dealt with, is not asked about', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptProposal(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F7', node: 'G3' }));
  await expect(page.getByTestId('status')).toHaveText('Claude Code filed F7 on Goal G3');
  await expect(agentNotice(page)).toHaveCount(0);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'proposal', id: 'P1', node: null }));
  const notice = agentNotice(page);
  await expect(notice).toBeVisible();
  // Rejected from Element Properties' link to it, the notice goes. The
  // link is reached by the keyboard: with the case's texts in two languages
  // (its Sn6 holds Japanese) the panel is long, and the notice at the
  // window's corner is over the link.
  await page.getByTestId('element-review-proposals').getByRole('button', { name: 'P1' }).press('Enter');
  await expect(page.getByTestId('review-proposal')).toContainText('P1');
  await page.getByTestId('review-proposal-reject').click();
  await page.getByTestId('proposal-reject-confirm').click();
  await expect(notice).toHaveCount(0);
});

test('a proposal shown from Element Properties leaves the selection where the user had it', async ({ page }) => {
  await opened(page);
  await keptFinding(page);
  // P1 answers F1 on G3 and changes G5 alone.
  await page.getByRole('tab', { name: /^Review/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^Review \(/ })).filter({ visible: true }).first().click();
  await reviewRow(page.getByTestId('review-list'), 'F1').click();
  await page.getByTestId('review-propose').click();
  await expect(page.getByTestId('proposal-banner')).toContainText('Previewing P1');
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG5( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G5');
  await page.getByTestId('element-statement').fill('The driver is warned within 1 s.');
  await page.locator('.af-canvas-host').focus();
  await page.getByTestId('proposal-close').click();
  await expect(page.getByTestId('proposal-banner')).toHaveCount(0);
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await expect.poll(async () => (await hook(page)).selected).toBe('G3');
  await page.getByTestId('element-review-proposals').getByRole('button', { name: 'P1' }).click();
  await expect(page.getByTestId('review-proposal')).toContainText('P1');
  expect((await hook(page)).selected).toBe('G3');
});

test('a finding the user resolved is not asked about again when reopened', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptFinding(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' }));
  const notice = agentNotice(page);
  await expect(notice).toBeVisible();
  // Resolved in the Review tab, without answering the notice.
  const name = /^Review( \(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('option').first().click();
  await page.getByTestId('review-resolve-start').click();
  await page.getByTestId('review-resolve-note').fill('Reworded.');
  await page.getByTestId('review-resolve').click();
  await expect(notice).toHaveCount(0);
  await page.getByTestId('review-view').click();
  await page.getByRole('menuitemcheckbox', { name: /^Show done/ }).click();
  if (await page.getByRole('menu').isVisible()) await page.keyboard.press('Escape');
  await page.getByTestId('review-panel').getByRole('option').first().click();
  await page.getByTestId('review-reopen').click();
  await expect(page.getByTestId('problem-counts')).toHaveText(/1 warning/);
  await expect(notice).toHaveCount(0);
});

test('the notice is worded in Japanese', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page, 'ja');
  await keptFinding(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' }));
  const notice = agentNotice(page, 'エージェントからの通知');
  await expect(notice).toContainText('Claude Code が');
  await expect(notice).toContainText('F1 を記録しました。今すぐ表示しますか？');
  await expect(notice.getByRole('button', { name: '表示' })).toBeVisible();
  await expect(notice.getByRole('button', { name: '後で' })).toBeVisible();
});

test('the notice takes no focus, F6 goes to its actions and back, and Escape there dismisses it', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] })));
  await opened(page);
  await keptFinding(page);
  // Its live region is in the page before the notice comes, so that it is announced.
  const live = page.locator('.datum-notice [role="status"][aria-live="polite"]');
  await expect(live).toBeAttached();
  await expect(live).toBeEmpty();
  const canvas = page.locator('.af-canvas-host');
  await canvas.focus();
  await page.evaluate(() => window.__assuranceForgeAgents!.filed({ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G3' }));
  const notice = agentNotice(page);
  await expect(notice).toBeVisible();
  // The announcement is the message alone; the actions are outside it.
  await expect(live).toHaveText('Claude Code filed F1 on Goal G3. View it now?');
  await expect(canvas).toBeFocused();
  await page.keyboard.press('F6');
  await expect(notice.getByRole('button', { name: 'Not now' })).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(notice.getByRole('button', { name: 'View' })).toBeFocused();
  await page.keyboard.press('F6');
  await expect(canvas).toBeFocused();
  await page.keyboard.press('F6');
  await expect(notice.getByRole('button', { name: 'Not now' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(notice).toHaveCount(0);
  await expect(live).toBeEmpty();
  await expect(canvas).toBeFocused();
});

test('the questions are worded in Japanese', async ({ page }) => {
  await opened(page, 'ja');
  const id = await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Claude Code に prechecks.sacm.xmi の読み取りを許可しますか？');
  await question.getByRole('button', { name: 'このセッションのみ' }).click();
  expect(await answered(page, id)).toBe('once');
  await ask(page, 'Claude Code', 'file');
  await expect(page.getByRole('alertdialog')).toContainText('Claude Code にこのレビューへの指摘と提案の記録を許可しますか？');
  await expect(page.getByRole('alertdialog').getByRole('button', { name: 'このクライアントには常に' })).toBeVisible();
  await page.getByRole('alertdialog').getByRole('button', { name: 'このセッションのみ' }).click();
  await ask(page, 'Claude Code', 'save');
  const saving = page.getByRole('alertdialog');
  await expect(saving).toHaveAccessibleName('Claude Code に prechecks.sacm.xmi とそのレビューの保存を許可しますか？');
  await expect(saving.getByRole('button', { name: 'このセッションのみ' })).toBeVisible();
  await expect(saving.getByRole('button', { name: 'このクライアントには常に' })).toHaveCount(0);
  await saving.getByRole('button', { name: 'このセッションのみ' }).click();
  await ask(page, 'Claude Code', 'citedFiles');
  const citing = page.getByRole('alertdialog');
  await expect(citing).toHaveAccessibleName('Claude Code に prechecks.sacm.xmi が引用するファイルの読み取りを許可しますか？');
  await expect(citing.getByRole('button', { name: 'このケースを開いている間' })).toBeVisible();
  await expect(citing.getByRole('button', { name: 'このクライアントには常に' })).toHaveCount(0);
});

test('a question the shell has dropped, as when the case changes, does not hold the window', async ({ page }) => {
  await opened(page);
  const id = await ask(page, 'Claude Code', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Allow Claude Code to read');
  // Dropped without the page being told: answering it is refused, and the page reads what waits again.
  await page.evaluate((asked) => window.__assuranceForgeAgents!.withdraw(asked), id);
  await question.getByRole('button', { name: 'For this session' }).click();
  await expect(page.getByRole('alertdialog')).toHaveCount(0);
  expect(await answered(page, id)).toBeNull();
});

test('a client that asks as the link starts is asked', async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem('assurance-forge.agents.v1', JSON.stringify({ on: true, always: [] }));
    window.__assuranceForgeAgentsAskOnStart = { client: 'Claude Code', need: 'read' };
  });
  await opened(page);
  await expect(page.getByRole('alertdialog')).toContainText('Allow Claude Code to read prechecks.sacm.xmi?');
});

test('turning agents on as the page starts is not undone by the setting kept', async ({ page }) => {
  // The shell is slow to listen: the setting kept (off) is handed over after the user's click.
  await page.addInitScript(() => {
    window.__assuranceForgeAgentsListenDelay = 1500;
  });
  await opened(page);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('checkbox').click();
  await expect(dialog.getByRole('checkbox')).toBeChecked();
  await page.waitForTimeout(2000);
  await expect(dialog.getByRole('checkbox')).toBeChecked();
  expect(await setting(page)).toEqual({ on: true, always: [] });
});

test('no agent is named once the user turns agents off', async ({ page }) => {
  await opened(page);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('checkbox').check();
  await page.evaluate(() => window.__assuranceForgeAgents!.request('Claude Code', 'review_packet', null));
  await expect(page.getByTestId('agents-button')).toHaveText('Agent: Claude Code');
  await dialog.getByRole('checkbox').uncheck();
  await expect(dialog.getByRole('checkbox')).not.toBeChecked();
  await expect(page.getByTestId('agents-button')).toHaveText('Agents: off');
  expect(await setting(page)).toEqual({ on: false, always: [] });
});

test('a client that gives no name is not quoted as having given one', async ({ page }) => {
  await opened(page);
  await ask(page, '', 'read');
  const question = page.getByRole('alertdialog');
  await expect(question.getByTestId('agent-ask-text')).toBeVisible();
  await expect(question.getByTestId('agent-ask-name-tip')).toHaveCount(0);
});

test('a client is shown by its title and allowed by its name', async ({ page }) => {
  await opened(page);
  await page.evaluate(() => window.__assuranceForgeAgents!.ask('claude-code', 'file', 'Claude Code'));
  const question = page.getByRole('alertdialog');
  await expect(question).toContainText('Allow Claude Code to file findings and proposals in this review?');
  await question.getByRole('button', { name: 'Always for this client' }).click();
  // Kept by its name, which does not change with the words it is shown by.
  await expect.poll(() => setting(page)).toEqual({ on: false, always: ['claude-code'] });
  await viewMenu(page, 'Agents…');
  const listed = page.getByRole('dialog', { name: 'Agents (MCP)' }).getByTestId('agents-client');
  await expect(listed).toHaveAttribute('data-client', 'claude-code');
  await expect(listed.locator('strong')).toHaveText('Claude Code');
});

test('the browser offers Agents (MCP) with its own link, off and dialling nothing until turned on (step 3)', async ({ page }) => {
  const dialled: string[] = [];
  page.on('websocket', (socket) => dialled.push(socket.url()));
  await page.setViewportSize({ width: 1280, height: 900 });
  // A port nothing listens on: the page dials it and finds nothing.
  await page.goto(`/?sample=${SAMPLE}&lang=en&agentsPort=47611`);
  await expect.poll(async () => (await hook(page))?.revision).toBe(1);
  await viewMenu(page, 'Agents…');
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await expect(dialog.getByRole('checkbox')).not.toBeChecked();
  await expect(page.getByTestId('agents-button')).toHaveText('Agents: off');
  expect(dialled).toEqual([]);
  // The box follows once the core's worker has the setting, a moment later.
  await dialog.getByRole('checkbox', { name: 'Let my agents reach this case' }).click();
  await expect(dialog.getByRole('checkbox')).toBeChecked();
  await expect(dialog.getByTestId('agents-pairing-code')).toBeVisible();
  await expect.poll(() => dialled[0]).toBe('ws://127.0.0.1:47611/');
});

test('the agents button is always on the menu bar, says whether agents are on and which is at work, and opens Agents… (#1464)', async ({ page }) => {
  await opened(page);
  const button = page.getByRole('banner').getByRole('button', { name: 'Agents: off' });
  await expect(button).toBeVisible();
  await button.click();
  const dialog = page.getByRole('dialog', { name: 'Agents (MCP)' });
  await dialog.getByRole('checkbox').check();
  await expect(page.getByTestId('agents-button')).toHaveText('Agents: on');
  // An agent at work is named: what it files is said in the status line, as before.
  await page.evaluate(() => window.__assuranceForgeAgents!.request('Claude Code', 'review_packet', null));
  await expect(page.getByTestId('agents-button')).toHaveText('Agent: Claude Code');
  await page.keyboard.press('Escape');
  await expect(dialog).toHaveCount(0);
  // Closing the dialog gives the button its focus back.
  await expect(page.getByTestId('agents-button')).toBeFocused();
});

test('the agents button reads in Japanese (#1464)', async ({ page }) => {
  await opened(page, 'ja');
  await expect(page.getByTestId('agents-button')).toHaveText('エージェント：オフ');
});
