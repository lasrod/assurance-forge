// The samples made by hand (step 2 of docs/roadmap/rebuild-testing.md, "The
// same edits as gestures"): each command the core rebuild runs to make a
// sample is made as the gesture a user makes (gestures.ts), from New case or,
// for a pattern file, New pattern…, and what Save writes is compared by meaning with what the commands
// made. Undo all gives the new case and redo all the same case, by as many
// edits at a time as undo keeps, and saving what was saved, opened again,
// changes nothing.
//
// One small sample on each pull request, in Chromium; every sample driven
// with AF_E2E_REBUILD=all, as the nightly run does, or one named by it.
//
// The core's side is an example of af-rebuild, built first
// (`cargo build -p af-rebuild --example gestures`; CI does);
// AF_GESTURES_BIN names another binary. Without one these tests are skipped
// on a developer's machine, and fail in CI.

import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

import { expect, test, type Page } from '@playwright/test';
import { Gestures, NOT_IN_A_CASE, type Script } from './gestures';
import { testTime, wait } from './waits';

const here = dirname(fileURLToPath(import.meta.url));
const binary = process.env.AF_GESTURES_BIN ?? resolve(here, '../../target/debug/examples', process.platform === 'win32' ? 'gestures.exe' : 'gestures');

/** Holds every command an argument in two modules and two languages needs, and no gap: the welcome page's example. */
const SMALL = 'assurance-forge-example.sacm.xmi';

/** The samples not driven though each of their commands has a gesture, with why. */
const NOT_DRIVEN: Record<string, string> = {
  'evidence.sacm.xmi': 'a term is offered as context only of a node whose statement uses it, and G2 does not use the term of C2',
};

test.skip(!existsSync(binary) && !process.env.CI, `no gestures at ${binary}: cargo build -p af-rebuild --example gestures`);
test.skip(({ browserName }) => browserName !== 'chromium', 'the gestures are the same in each browser, whose own differences the other specs hold');

// A trace's pictures of the page take most of the time of so many small
// actions, and a failure names its step: what was done is kept, not them.
test.use({ trace: { mode: 'retain-on-failure', screenshots: false, snapshots: false }, screenshot: 'only-on-failure' });

const ask = (...args: string[]) => execFileSync(binary, args, { encoding: 'utf8', maxBuffer: 1 << 28 }).trimEnd();

/** What making a sample takes: the pattern editor or not, and the kinds of its commands. */
interface Takes {
  pattern: boolean;
  commands: string[];
}

/** The samples `af-rebuild` makes. */
const samples: Record<string, Takes> = existsSync(binary) ? (JSON.parse(ask('samples')) as Record<string, Takes>) : { [SMALL]: { pattern: false, commands: [] } };
/** The commands that make `sample` and that a case, which it is, offers no gesture for. */
const undriven = (sample: string) => (samples[sample]!.pattern ? [] : samples[sample]!.commands.filter((kind) => kind in NOT_IN_A_CASE));

const asked = process.env.AF_E2E_REBUILD ?? '';
const driven = asked === 'all' ? Object.keys(samples).filter((sample) => undriven(sample).length === 0 && !(sample in NOT_DRIVEN)) : asked ? asked.split(',') : [SMALL];

const revision = (page: Page) => page.evaluate(() => window.__assuranceForge?.revision ?? null);

async function save(page: Page): Promise<string> {
  const [download] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Control+s')]);
  return readFileSync((await download.path())!, 'utf8');
}

/** What differs by meaning between the case the commands made and the one saved. */
function differences(expected: string, saved: string, name: string): string[] {
  const at = (which: string) => test.info().outputPath(`${name}-${which}.sacm`);
  writeFileSync(at('expected'), expected);
  writeFileSync(at('saved'), saved);
  return ask('same', at('expected'), at('saved')).split('\n').filter(Boolean);
}

/** Presses `key` until the case is `steps` revisions on: each press one step. */
async function steps(page: Page, key: string, count: number) {
  await page.locator('.af-canvas-host').focus();
  for (let done = 0; done < count; done += 1) {
    const before = (await revision(page))!;
    await page.keyboard.press(key);
    try {
      await page.waitForFunction((at) => (window.__assuranceForge?.revision ?? 0) > at, before, { timeout: wait(5_000) });
    } catch {
      throw new Error(`${key} ${done + 1} of ${count} changed nothing; the status line says “${(await page.getByTestId('status').textContent()) ?? ''}”`);
    }
  }
}

test('every command of every sample has a gesture, and what a case offers none for is listed with why', () => {
  const kinds = new Set(Object.values(samples).flatMap(({ commands }) => commands));
  const inCases = new Set(Object.values(samples).flatMap(({ pattern, commands }) => (pattern ? [] : commands)));
  const gestures = new Set(Object.keys(new Gestures(null as unknown as Page, { steps: [] } as unknown as Script).gestures));
  expect([...kinds].filter((kind) => !gestures.has(kind)), 'commands without a gesture').toEqual([]);
  expect(Object.keys(NOT_IN_A_CASE).filter((kind) => !inCases.has(kind)), 'listed as not in a case, and in no case').toEqual([]);
  expect(Object.keys(NOT_DRIVEN).filter((sample) => !(sample in samples) || undriven(sample).length > 0), 'listed as not driven, and no such sample or already left out').toEqual([]);
});

for (const sample of driven) {
  test(`${sample} is made by hand, undone to the new case, made again, and saved as it was`, async ({ page }) => {
    const script = JSON.parse(ask('script', sample)) as Script;
    const ran = script.steps.filter((step) => step.outcome.is === 'ran');
    for (const step of script.steps) {
      if (step.outcome.is === 'refused') test.info().annotations.push({ type: 'refused by the core', description: `${step.construct}: ${step.outcome.code}` });
      if (step.outcome.is === 'blocked') test.info().annotations.push({ type: 'not made', description: `${step.construct}, by ${step.outcome.by}` });
    }
    test.setTimeout(testTime(30_000 + ran.length * 1_500));
    // A press on what is not there fails then, not at the test's end.
    page.setDefaultTimeout(wait(10_000));
    await page.setViewportSize({ width: 1600, height: 1000 });
    await page.goto('/?lang=en&theme=light');
    const gestures = new Gestures(page, script);
    await gestures.start();

    // Undo takes back so many edits at most: a longer build is undone and
    // redone each time it has made that many, each time to the case before them.
    let saved = script.started;
    let since = 0;
    const undoneAndRedone = async () => {
      const before = saved;
      const made = gestures.steps - since;
      saved = await save(page);
      await test.step(`${made} undone, then redone`, async () => {
        await steps(page, 'Control+z', made);
        const undone = await save(page);
        // The new case is written by the core here, and as the interface saves it there: compared by meaning.
        if (since === 0) expect(differences(script.started, undone, 'undone'), 'undone, beside the new case').toEqual([]);
        else expect(undone, 'undone, as it was saved before').toBe(before);
        await steps(page, 'Control+y', made);
        expect(await save(page), 'redone, as it was saved').toBe(saved);
      });
      since = gestures.steps;
    };
    for (const step of ran) {
      // One gesture may take several undo steps, never as many as this leaves.
      if (gestures.steps - since > script.history - 10) await undoneAndRedone();
      await gestures.do(step);
    }
    expect(differences(script.rebuilt, await save(page), 'made'), 'the case made by hand, beside the one the commands made').toEqual([]);
    await undoneAndRedone();

    await test.step('opened again', async () => {
      const before = (await revision(page))!;
      await page.getByTestId('open-file').setInputFiles({ name: 'again.sacm.xmi', mimeType: 'application/xml', buffer: Buffer.from(saved) });
      await expect(page).toHaveTitle(`again.sacm.xmi – ${script.pattern ? 'Pattern – ' : ''}Assurance Forge`);
      // A file opened is a revision on from the last.
      await expect.poll(() => revision(page)).toBeGreaterThan(before);
      expect(await save(page), 'opened and saved again').toBe(saved);
    });
  });
}
