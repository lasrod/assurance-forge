// Save when I accept a proposal, in the real desktop application (SG9 of
// the agent save plan, option 1 of #1045), driven over WebView2's CDP as its
// user would: the setting turned on in Review ▸ Agents…, a proposal
// made in the Review tab and accepted, and the case and its review then on
// disk with no dialog; then a second accept whose save is refused, as the
// file changed on disk, which leaves the accept made and says both. The
// case is a copy in the run's own folder, and the window runs on a WebView2
// profile of the run's own there, so the user's own settings are neither
// read nor changed (#1922). The shell still lists the copy under the user's
// recent files, which have no folder of a run's own.
//
// Windows, run locally (CI has no window to drive), the release application
// built first:
//
//   pnpm --dir ui build
//   cargo build -p af-desktop --release --features custom-protocol
//   node ui/scripts/desktop-save-on-accept.mjs <screenshots folder>
//
// Exits non-zero when a check fails.

import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { openAgentsDialog } from './agents-dialog.mjs';

const repo = fileURLToPath(new URL('../..', import.meta.url));
const out = process.argv[2] ?? join(process.env.TEMP ?? '/tmp', `af-save-on-accept-shots-${process.pid}`);
mkdirSync(out, { recursive: true });
const { chromium, expect } = await import(pathToFileURL(join(repo, 'ui/node_modules/@playwright/test/index.mjs')).href);

const run = join(process.env.TEMP ?? '/tmp', `af-save-on-accept-${process.pid}`);
rmSync(run, { recursive: true, force: true });
mkdirSync(run, { recursive: true });
const sample = join(run, 'prechecks.sacm.xmi');
copyFileSync(join(repo, 'testdata/sacm/prechecks.sacm.xmi'), sample);
const report = join(run, 'prechecks.review.json');
const KEY = 'assurance-forge.save-on-accept.v1';
const PROPOSED = 'Unintended braking is detected within 50 ms.';
const AGAIN = 'Unintended braking is detected within 40 ms.';

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const desktop = spawn(join(repo, 'target/release/af-desktop.exe'), [sample], {
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--remote-debugging-port=9334',
    WEBVIEW2_USER_DATA_FOLDER: join(run, 'webview'),
  },
  stdio: 'ignore',
});
let browser;
for (let tries = 0; tries < 60 && !browser; tries += 1) {
  await wait(500);
  browser = await chromium.connectOverCDP('http://127.0.0.1:9334').catch(() => undefined);
}
if (!browser) {
  desktop.kill();
  throw new Error('no window');
}
const page = browser.contexts()[0].pages()[0];
const shot = (name) => page.screenshot({ path: join(out, `${name}.png`) });
let failed = false;

async function reviewTab() {
  const name = /^Review( ?\(\d+\))?$/;
  await page.getByRole('tab', { name }).or(page.locator('.datum-rail').getByRole('button', { name })).filter({ visible: true }).first().click();
  await expect(page.getByTestId('review-panel')).toBeVisible();
}

/** A new proposal on G3 setting its statement to `text`, accepted from the Review tab. */
async function proposeAndAccept(text, id) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem', { name: /\bG3$/ }).first().click();
  await reviewTab();
  await page.getByTestId('review-propose-new').click();
  await expect(page.getByTestId('proposal-banner')).toContainText(`Previewing ${id}`);
  await page.getByTestId('element-statement').fill(text);
  await page.locator('.af-canvas-host').focus();
  await reviewTab();
  await page.getByTestId('review-proposal-accept').click();
  await page.getByTestId('proposal-accept-confirm').click();
}

try {
  await page.getByText('Unintended braking is mitigated.').first().waitFor({ timeout: 20000 });

  // The user turns the setting on.
  const dialog = await openAgentsDialog(page);
  const box = dialog.getByRole('checkbox', { name: 'Save when I accept a proposal' });
  await expect(box).not.toBeChecked();
  await box.check();
  await expect(box).toBeChecked();
  await shot('setting');
  await dialog.getByTestId('agents-close').click();
  await expect(dialog).toHaveCount(0);
  expect(await page.evaluate((key) => localStorage.getItem(key), KEY)).toBe('on');

  // An accept saves the case and its review, with no dialog.
  const before = readFileSync(sample, 'utf8');
  await proposeAndAccept(PROPOSED, 'P1');
  await expect(page.getByTestId('status')).toHaveText('Proposal P1 accepted. Saved prechecks.sacm.xmi. Review saved to prechecks.review.json.');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByTestId('modified')).toHaveCount(0);
  await expect(page.getByTestId('review-modified')).toHaveCount(0);
  const saved = readFileSync(sample, 'utf8');
  if (saved === before || !saved.includes(PROPOSED)) throw new Error('the case on disk does not hold the accepted statement');
  if (!existsSync(report) || !readFileSync(report, 'utf8').includes('"accepted"')) throw new Error('the review on disk does not hold the accept');
  await shot('saved');
  console.log('saved on accept: the case and its review');

  // Another program changes the file: the next accept is made, its save refused.
  const theirs = saved.replace(PROPOSED, 'Changed by another program.');
  writeFileSync(sample, theirs);
  await proposeAndAccept(AGAIN, 'P2');
  await expect(page.getByTestId('status')).toContainText('Proposal P2 accepted. Not saved. Changed on disk');
  await expect(page.getByTestId('element-statement')).toHaveValue(AGAIN);
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
  if (readFileSync(sample, 'utf8') !== theirs) throw new Error('the file changed on disk was written over');
  await shot('refused');
  console.log('a refused save left the accept made');
} catch (error) {
  failed = true;
  console.error(error);
  await shot('failure').catch(() => undefined);
} finally {
  desktop.kill();
  // WebView2's processes hold the profile for a while after the window has gone.
  for (let tries = 0; tries < 60 && existsSync(run); tries += 1) {
    await wait(250);
    try {
      rmSync(run, { recursive: true, force: true });
    } catch {
      // Held still: tried again.
    }
  }
  if (existsSync(run)) console.log(`left behind: ${run}`);
}
process.exit(failed ? 1 : 0);
