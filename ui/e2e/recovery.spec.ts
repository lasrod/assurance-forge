// The recovery copy (milestone 2, step 3): while the case has changes that
// are not saved, the page keeps a copy in this browser's IndexedDB; a page
// that ends without closing the file leaves it, and opening the file again
// offers it back before anything else.

import { expect, test, type BrowserContext, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { toggletipSaid } from './patterns';
import { copies, crash } from './recovery-copies';
import { listenToStatus, statusHeard } from './status-said';

const SAMPLE = 'sacm_example_core_argument.sacm.xmi';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const canvas = (page: Page) => page.locator('canvas.af-canvas');
const status = (page: Page) => page.getByTestId('status');
const modified = (page: Page) => page.getByTestId('modified');
const dialog = (page: Page) => page.getByRole('alertdialog');

async function opened(page: Page, query = '') {
  await page.goto(`/?sample=${SAMPLE}${query}`);
  await expect.poll(async () => (await hook(page))?.revision).toBeGreaterThanOrEqual(1);
}

/** Adds a Goal under the top claim from its menu: a change not saved. */
async function change(page: Page) {
  const box = (await canvas(page).boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === 'cl_top')!.bounds;
  const view = state.viewport!;
  await page.mouse.click(
    box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX,
    box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY,
    { button: 'right' },
  );
  await page.getByRole('menu').getByRole('menuitem', { name: 'Add Goal' }).click();
  await expect(status(page)).toHaveText(/^Goal G\d+ added\.$/);
}

/**
 * A change kept, then the page ends without closing the file, as a crash
 * ends it: no `beforeunload`, nothing given up. Answers a new page in the
 * same browser, which shares its IndexedDB.
 */
async function crashAfterAChange(page: Page, context: BrowserContext, query = ''): Promise<Page> {
  await opened(page, query);
  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await crash(page);
  return context.newPage();
}

async function fileMenu(page: Page) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  return page.getByRole('menu', { name: 'File' });
}

test('a copy a crash left is offered on open; Restore makes one change that Undo takes back', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again);
  await expect(dialog(again)).toBeVisible();
  await expect(dialog(again)).toContainText(`Restore the changes to ${SAMPLE}?`);
  await expect(dialog(again)).toContainText('Unsaved changes, kept at');
  // Undo is said after Restore, not before it (DRc4).
  await expect(dialog(again)).not.toContainText('Undo');
  await expect(again.getByTestId('recovery-base-changed')).toBeHidden();
  // The file as saved, until it is decided.
  expect((await hook(again)).diagram!.diagram.nodes).toHaveLength(8);
  await again.getByTestId('recovery-restore').click();
  await expect(status(again)).toHaveText('Changes restored. Edit ▸ Undo takes them back.');
  await expect(modified(again)).toBeVisible();
  await expect.poll(async () => (await hook(again)).diagram!.diagram.nodes.length).toBe(9);

  await again.keyboard.press('Control+z');
  await expect(modified(again)).toBeHidden();
  await expect.poll(async () => (await hook(again)).diagram!.diagram.nodes.length).toBe(8);
  // Back in its saved state: the copy goes.
  await expect.poll(() => copies(again)).toEqual([]);
});

test('a copy of changes to other content says so in a short line, with what restoring does behind its warning sign (DRc2)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await again.goto('/?lang=en');
  // A file of the same name, holding another case.
  const other = readFileSync(fileURLToPath(new URL('../../testdata/sacm/prechecks.sacm.xmi', import.meta.url)));
  await again.getByTestId('open-file').setInputFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: other });
  await expect(dialog(again)).toBeVisible();
  const changed = again.getByTestId('recovery-base-changed');
  await expect(changed).toContainText('The file opened holds other content.');
  await expect(changed).not.toContainText('Restored');
  const tip = again.getByTestId('recovery-base-changed-tip');
  await tip.getByRole('button', { name: 'Warning about the file' }).click();
  await expect(await toggletipSaid(tip)).toHaveText('Warning: The changes were made to another file. Restored, they replace what this one holds.');
});

// #1113: the question is described by its sentences, the warning's among them, and not by the label of the
// warning sign inside that paragraph.
test('the question with a warning is described by its sentences, not by its warning sign’s label (#1113)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await again.goto('/?lang=en');
  const other = readFileSync(fileURLToPath(new URL('../../testdata/sacm/prechecks.sacm.xmi', import.meta.url)));
  await again.getByTestId('open-file').setInputFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: other });
  const question = dialog(again);
  await expect(question.getByTestId('recovery-base-changed-tip').getByRole('button', { name: 'Warning about the file' })).toBeVisible();
  const intro = (await question.getByTestId('recovery-intro').textContent())!;
  const also = question.getByTestId('recovery-also');
  const counts = (await also.count()) > 0 ? ` ${await also.textContent()}` : '';
  await expect(question).toHaveAccessibleDescription(`${intro} The file opened holds other content.${counts}`);
});

test('Escape restores, since Undo takes it back', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again);
  await expect(dialog(again)).toBeVisible();
  await again.keyboard.press('Escape');
  await expect(status(again)).toHaveText('Changes restored. Edit ▸ Undo takes them back.');
  await expect.poll(async () => (await hook(again)).diagram!.diagram.nodes.length).toBe(9);
});

test('the question starts on Restore, the answer that loses nothing (#1059)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again);
  await expect(dialog(again)).toBeVisible();
  await expect(again.getByTestId('recovery-restore')).toBeFocused();
  // Discard, which cannot be undone, is a Shift+Tab away, not the first Tab stop.
  await again.keyboard.press('Shift+Tab');
  await expect(again.getByTestId('recovery-discard')).toBeFocused();
  await again.keyboard.press('Tab');
  await again.keyboard.press('Enter');
  await expect(status(again)).toHaveText('Changes restored. Edit ▸ Undo takes them back.');
});

/**
 * Opens the sample from the welcome page's Open a file…, by the keyboard, as
 * #1060 found it, or by the mouse, which in WebKit leaves the button unfocused.
 */
async function openFromWelcome(page: Page, by: 'keyboard' | 'mouse') {
  await page.goto('/?lang=en');
  const open = page.getByRole('button', { name: 'Open a file…' });
  await expect(open).not.toHaveAttribute('aria-disabled', 'true');
  const chooser = page.waitForEvent('filechooser');
  if (by === 'mouse') await open.click();
  else {
    await open.focus();
    await page.keyboard.press('Enter');
  }
  const bytes = readFileSync(fileURLToPath(new URL(`../../testdata/sacm/${SAMPLE}`, import.meta.url)));
  await (await chooser).setFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: bytes });
}

for (const by of ['keyboard', 'mouse'] as const) {
  for (const answer of ['recovery-restore', 'recovery-discard'] as const) {
    test(`answered by ${answer === 'recovery-restore' ? 'Restore' : 'Discard'} after an open from the welcome page by the ${by}, focus goes to the canvas, not the page (#1060)`, async ({ page, context }) => {
      const again = await crashAfterAChange(page, context);
      await openFromWelcome(again, by);
      await expect(dialog(again)).toBeVisible();
      await again.getByTestId(answer).press('Enter');
      await expect(dialog(again)).toBeHidden();
      await expect(again.locator('.af-canvas-host')).toBeFocused();
    });
  }
}

test('answered after a start with the file, as the desktop opens one it was given, focus goes to the canvas, not the page (#1060)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again);
  await expect(dialog(again)).toBeVisible();
  await again.keyboard.press('Escape');
  await expect(dialog(again)).toBeHidden();
  await expect(again.locator('.af-canvas-host')).toBeFocused();
});

// The desktop's question about a review report beside the case (RR9), a
// report stood in for the browser's build: it opens after the case, on its
// own, and answered returns focus to the diagram, not the page (#1060).
for (const answer of ['Not now', 'Escape'] as const) {
  test(`the report beside a case it starts with, answered by ${answer}, returns focus to the canvas, not the page (#1060)`, async ({ page }) => {
    await opened(page, '&besideReport=fake');
    const beside = page.getByRole('dialog', { name: 'Open the review beside this case?' });
    await expect(beside).toBeVisible();
    if (answer === 'Escape') await page.keyboard.press('Escape');
    else await beside.getByRole('button', { name: 'Not now' }).press('Enter');
    await expect(beside).toBeHidden();
    await expect(page.locator('.af-canvas-host')).toBeFocused();
  });
}

// The open's message is written in the same task as the recovery question
// opens: said all the same, by the status line the dialog leaves exposed
// (#1061, WCAG 4.1.3; DATUM's StatusBarMessage, lasrod/datum-ui#131).
test('the open’s message is heard though the recovery question opens with it (#1061)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await listenToStatus(again);
  await opened(again);
  await expect(dialog(again)).toBeVisible();
  await expect.poll(async () => (await statusHeard(again)).some((text) => /\bnodes\b/.test(text))).toBe(true);
});

// The report beside the case found half a second after Discard, as on a
// slow disk: its question opens frames after Discard's message, which the
// status line has said, and which it holds where assistive technology can
// still reach it while the question is open (#1061, WCAG 4.1.3; DATUM's
// StatusBarMessage, lasrod/datum-ui#131). Said once, not again.
test('Discard’s message stays exposed when a question opens frames after it (#1061)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await listenToStatus(again);
  await opened(again, '&besideReport=slow');
  await again.getByTestId('recovery-discard').click();
  await expect(status(again)).toHaveText('The copy of the changes was discarded.');
  const beside = again.getByRole('dialog', { name: 'Open the review beside this case?' });
  await expect(beside).toBeVisible();
  // Not hidden by the question, as the page around it is.
  await expect.poll(() => status(again).evaluate((element) => element.closest('[inert], [aria-hidden="true"]') === null)).toBe(true);
  await expect(again.getByRole('status').filter({ hasText: 'The copy of the changes was discarded.' }).first()).toBeVisible();
  const heard = async () => (await statusHeard(again)).filter((text) => text === 'The copy of the changes was discarded.').length;
  await expect.poll(heard).toBe(1);
  await beside.getByRole('button', { name: 'Not now' }).click();
  await expect(beside).toBeHidden();
  // Not said again as the page is exposed again: still once a few frames later, when a repeat would have come.
  const frames = () => again.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(done)))));
  for (let check = 0; check < 3; check++) {
    await frames();
    expect(await heard()).toBe(1);
  }
});

/**
 * Opens the sample from the welcome page of `page`, the browser's storage
 * failing the first `reads` reads of the copy, as it may for a moment.
 */
async function openedFailing(page: Page, reads: number) {
  await page.goto('/');
  await expect(page.getByRole('menuitem', { name: 'File', exact: true })).toBeVisible();
  await expect.poll(() => page.workers().some((each) => each.url().includes('wasm.worker'))).toBe(true);
  const worker = page.workers().find((each) => each.url().includes('wasm.worker'))!;
  // The recovery copy is read in the core's worker, whose storage is its own to break.
  await worker.evaluate((failures) => {
    let left = failures;
    const get = IDBObjectStore.prototype.get;
    IDBObjectStore.prototype.get = function (this: IDBObjectStore, key: IDBValidKey) {
      if (this.name === 'copies' && left > 0) {
        left -= 1;
        throw new DOMException('Internal error.', 'UnknownError');
      }
      return get.call(this, key);
    } as typeof get;
  }, reads);
  const bytes = await (await page.request.get(`/samples/${SAMPLE}`)).body();
  await page.getByTestId('open-file').setInputFiles({ name: SAMPLE, mimeType: 'application/xml', buffer: bytes });
  await expect.poll(async () => (await hook(page))?.revision).toBeGreaterThanOrEqual(1);
}

const AT_WORK = 'Another window has changes to this file that are not saved.';

test('the copy of a tab still open is not offered in another, nor removed by it, and is offered once that tab is gone (#1828)', async ({ page, context }) => {
  await opened(page);
  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  const second = await context.newPage();
  await opened(second);
  await expect(status(second)).toHaveText(AT_WORK);
  await change(second);
  // Kept beside the first's, which was not asked about.
  await expect(status(second)).toHaveText('Another copy of unsaved changes is kept in this browser. It is offered when the file is opened and no other tab is using it.');
  await expect(dialog(second)).toBeHidden();
  expect(await setAside(second)).toHaveLength(1);
  await (await fileMenu(second)).getByRole('menuitem', { name: 'Close' }).click();
  await second.getByTestId('unsaved-discard').click();
  await expect.poll(async () => (await setAside(second)).length).toBe(0);
  expect(await copies(second)).toEqual([SAMPLE]);

  await crash(page);
  await opened(second);
  await expect(dialog(second)).toBeVisible();
  await second.getByTestId('recovery-restore').click();
  await expect(modified(second)).toBeVisible();
  const third = await context.newPage();
  await opened(third);
  // Said once the copies have been looked through: none of them is offered.
  await expect(status(third)).toHaveText(AT_WORK);
  await expect(dialog(third)).toBeHidden();
});

test('a copy offered in two tabs is taken by one, and the other keeps its own (#1828)', async ({ page, context }) => {
  const first = await crashAfterAChange(page, context);
  const second = await context.newPage();
  for (const tab of [first, second]) {
    await opened(tab);
    await expect(dialog(tab)).toBeVisible();
  }
  await first.getByTestId('recovery-restore').click();
  await expect(modified(first)).toBeVisible();
  await second.getByTestId('recovery-restore').click();
  await expect(second.getByRole('alert').or(status(second)).filter({ hasText: 'Another window has used or changed the copy since you were asked.' }).first()).toBeVisible();
  await expect(modified(second)).toBeHidden();
  await change(second);
  await expect.poll(async () => (await setAside(second)).length).toBe(1);
  expect(await copies(second)).toEqual([SAMPLE]);
});

test('a page loaded again is offered the copy it kept itself (#1828)', async ({ page }) => {
  await opened(page);
  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  page.on('dialog', (leave) => void leave.accept());
  await opened(page);
  await expect(dialog(page)).toBeVisible();
});

test('a copy the storage does not give the first time is still offered (#1747)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await openedFailing(again, 1);
  await expect(dialog(again)).toBeVisible();
  await again.getByTestId('recovery-restore').click();
  await expect(modified(again)).toBeVisible();
});

test('a copy that cannot be read is said and kept, and offered after what is changed meanwhile (#1747)', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await openedFailing(again, 2);
  await expect(status(again)).toHaveText(
    'Any copy of changes to this file could not be read just now. It is kept, and offered when the file is next opened.',
  );
  await expect(dialog(again)).toBeHidden();
  expect(await copies(again)).toEqual([SAMPLE]);
  await change(again);
  await expect(status(again)).toHaveText('Another copy of unsaved changes is kept in this browser. It is offered when the file is opened and no other tab is using it.');
  await crash(again);

  const last = await context.newPage();
  await opened(last);
  await expect(dialog(last)).toBeVisible();
  await last.getByTestId('recovery-discard').click();
  await expect(dialog(last)).toContainText('from another session');
  await last.getByTestId('recovery-restore').click();
  await expect(modified(last)).toBeVisible();
  // The session's copy from then on, and nothing more to offer once given up.
  await expect.poll(async () => (await setAside(last)).length).toBe(1);
  await (await fileMenu(last)).getByRole('menuitem', { name: 'Close' }).click();
  await last.getByTestId('unsaved-discard').click();
  await opened(last);
  await expect(dialog(last)).toBeHidden();
});

/** The copies set aside in the browser of `page`, after `change` of the two stores. */
const setAside = (page: Page, change: { copy?: { name: string; copy: string }; aside?: { name: string; copy: string }; clear?: boolean } = {}) =>
  page.evaluate(
    (made) =>
      new Promise<{ copy: string }[]>((resolve, reject) => {
        const opening = indexedDB.open('assurance-forge-recovery');
        opening.onupgradeneeded = () => {
          opening.result.createObjectStore('copies', { keyPath: 'name' });
          opening.result.createObjectStore('set-aside', { autoIncrement: true });
        };
        opening.onerror = () => reject(opening.error);
        opening.onsuccess = () => {
          const transaction = opening.result.transaction(['copies', 'set-aside'], 'readwrite');
          const copies = transaction.objectStore('copies');
          const aside = transaction.objectStore('set-aside');
          if (made.clear) copies.clear();
          if (made.copy) copies.put(made.copy);
          if (made.aside) aside.add({ ...made.aside, setAsideAt: 1, earlier: true });
          const all = aside.getAll();
          transaction.oncomplete = () => {
            opening.result.close();
            resolve(all.result);
          };
          transaction.onerror = () => reject(transaction.error);
        };
      }),
    change,
  );

test('a copy set aside is restored without replacing one there by then (#1747)', async ({ page, context }) => {
  // One this version reads: what a keep writes.
  await opened(page);
  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  const copy = await page.evaluate(
    (name) =>
      new Promise<string>((resolve) => {
        const opening = indexedDB.open('assurance-forge-recovery');
        opening.onsuccess = () => {
          const kept = opening.result.transaction('copies').objectStore('copies').get(name);
          kept.onsuccess = () => {
            opening.result.close();
            resolve(kept.result.copy);
          };
        };
      }),
    SAMPLE,
  );
  await crash(page);
  const again = await context.newPage();
  await again.goto('/');
  await setAside(again, { clear: true, aside: { name: SAMPLE, copy } });
  await opened(again);
  await expect(dialog(again)).toContainText('from another session');
  await setAside(again, { copy: { name: SAMPLE, copy: 'another tab’s' } });
  await again.getByTestId('recovery-restore').click();
  await expect(modified(again)).toBeVisible();
  expect(await setAside(again)).toHaveLength(1);
});

test('a copy that cannot be read is asked about: kept unless Discard is chosen (#1747, #1783)', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('menuitem', { name: 'File', exact: true })).toBeVisible();
  // One of a later version; and one whose SACM is not SACM, which no later version reads either.
  const later = JSON.stringify({ format: 'assurance-forge-recovery', version: 999 });
  const damaged = JSON.stringify({ format: 'assurance-forge-recovery', version: 1, name: SAMPLE, base: '', writtenAt: 1, xmi: 'not SACM' });
  expect(await setAside(page, { copy: { name: SAMPLE, copy: later }, aside: { name: SAMPLE, copy: damaged } })).toHaveLength(1);
  const asked = page.getByRole('alertdialog');
  // What is kept, to the letter.
  const kept = async () => (await setAside(page)).map((each) => each.copy).sort();
  await opened(page);
  await expect(asked).toHaveAccessibleName(`Discard the copy of changes to ${SAMPLE}?`);
  await expect(page.getByTestId('unread-copy')).toContainText('a later version may.');
  await expect(page.getByTestId('unread-copy-keep')).toBeFocused();
  await page.keyboard.press('Escape');
  // The next, kept too: neither is gone.
  await expect(page.getByTestId('unread-copy')).toContainText('not SACM 2.3');
  await expect(asked).toHaveAccessibleName(`Discard another copy of changes to ${SAMPLE}?`);
  await expect(page.getByTestId('unread-copy-keep')).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(asked).toHaveCount(0);
  await expect(status(page)).toHaveText('The copy that cannot be read was kept.');
  await expect(page.locator('.af-canvas-host')).toBeFocused();
  expect(await kept()).toEqual([later, damaged].sort());
  // The one a later version may read is asked about at each opening, and goes once Discard is chosen.
  await opened(page);
  await expect(page.getByTestId('unread-copy')).toContainText('a later version may.');
  await page.getByTestId('unread-copy-discard').click();
  await expect(status(page)).toHaveText('The copy of the changes was discarded.');
  await expect(asked).toHaveCount(0);
  expect(await kept()).toEqual([damaged]);
  await opened(page);
  await expect(canvas(page)).toBeVisible();
  await expect(status(page)).not.toContainText('cannot be read');
  await expect(asked).toHaveCount(0);
});

test('a double click on Discard deletes the one copy shown, and not the next (#1783)', async ({ page, context }) => {
  // The changes a crash left, kept beside a copy that cannot be read.
  const again = await crashAfterAChange(page, context);
  const damaged = JSON.stringify({ format: 'assurance-forge-recovery', version: 1, name: SAMPLE, base: '', writtenAt: 1, xmi: 'not SACM' });
  await again.goto('/');
  await expect(again.getByRole('menuitem', { name: 'File', exact: true })).toBeVisible();
  const work = await again.evaluate(
    (name) =>
      new Promise<string>((resolve) => {
        const opening = indexedDB.open('assurance-forge-recovery');
        opening.onsuccess = () => {
          const kept = opening.result.transaction('copies').objectStore('copies').get(name);
          kept.onsuccess = () => {
            opening.result.close();
            resolve(kept.result.copy);
          };
        };
      }),
    SAMPLE,
  );
  // `held`: how long the second press is held; past the 0.7 s in which no other is taken, it began too early still.
  for (const [between, held] of [[60, 0], [200, 0], [350, 0], [200, 900]] as const) {
    const there = await setAside(again);
    await setAside(again, { clear: true, copy: { name: SAMPLE, copy: damaged }, ...(there.length === 0 && { aside: { name: SAMPLE, copy: work } }) });
    await opened(again);
    await expect(again.getByTestId('unread-copy-discard')).toBeVisible();
    // Both presses from inside the page, so that a busy machine does not
    // stretch the pause between them, at one place, as a hand leaves it.
    const second = await again.evaluate(
      async ({ between, held }) => {
        const wait = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
        const place = document.querySelector('[data-testid="unread-copy-discard"]')!.getBoundingClientRect();
        const at = { clientX: place.x + place.width / 2, clientY: place.y + place.height / 2, bubbles: true, cancelable: true, detail: 1 };
        const press = async (held: number) => {
          const on = document.elementFromPoint(at.clientX, at.clientY)?.closest('button');
          if (!on) return null;
          on.dispatchEvent(new PointerEvent('pointerdown', { ...at, detail: 0 }));
          // What the browser does by itself with a press of the user's.
          if (on.dispatchEvent(new MouseEvent('mousedown', at))) on.focus();
          if (held > 0) await wait(held);
          on.dispatchEvent(new MouseEvent('mouseup', at));
          if (on.isConnected) on.dispatchEvent(new MouseEvent('click', at));
          return on.dataset.testid;
        };
        await press(0);
        await wait(between);
        // The held one begins as soon as the next question is there, however
        // long the browser takes to draw it.
        const next = () => document.elementFromPoint(at.clientX, at.clientY)?.closest<HTMLElement>('[data-testid="recovery-discard"]');
        for (let looks = 0; held > 0 && !next() && looks < 1000; looks += 1) await wait(10);
        return press(held);
      },
      { between, held },
    );
    // Held, it is on the next question for certain; else that may not be there yet.
    if (held > 0) expect(second).toBe('recovery-discard');
    await expect(again.getByTestId('recovery-intro')).toBeVisible();
    await again.waitForTimeout(300);
    await expect(again.getByTestId('recovery-intro')).toBeVisible();
    // The focus stays on the answer that loses nothing, for the key pressed next.
    await expect(again.getByTestId('recovery-restore')).toBeFocused();
    expect((await setAside(again)).map((each) => each.copy)).toEqual([work]);
  }
  // Pressed once it has been seen, it does what it says.
  await again.waitForTimeout(700);
  await again.getByTestId('recovery-discard').click();
  await expect(status(again)).toHaveText('The copy of the changes was discarded.');
  expect(await setAside(again)).toEqual([]);
});

test('Discard deletes the copy, and the file opens next time without asking', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again);
  await again.getByTestId('recovery-discard').click();
  await expect(status(again)).toHaveText('The copy of the changes was discarded.');
  await expect(modified(again)).toBeHidden();
  expect(await copies(again)).toEqual([]);
  await again.reload();
  await expect.poll(async () => (await hook(again))?.revision).toBeGreaterThanOrEqual(1);
  await expect(dialog(again)).toBeHidden();
});

test('a copy goes with a save, and with changes given up by Close', async ({ page }) => {
  await opened(page);
  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await Promise.all([page.waitForEvent('download'), page.keyboard.press('Control+s')]);
  await expect(modified(page)).toBeHidden();
  await expect.poll(() => copies(page)).toEqual([]);

  await change(page);
  await expect.poll(() => copies(page)).toEqual([SAMPLE]);
  await (await fileMenu(page)).getByRole('menuitem', { name: 'Close' }).click();
  await page.getByTestId('unsaved-discard').click();
  await expect.poll(() => copies(page)).toEqual([]);
});

test('the question is in Japanese', async ({ page, context }) => {
  const again = await crashAfterAChange(page, context);
  await opened(again, '&lang=ja');
  await expect(dialog(again)).toContainText(`${SAMPLE} への変更を復元しますか？`);
  await expect(again.getByTestId('recovery-restore')).toHaveText('復元');
  await expect(again.getByTestId('recovery-discard')).toHaveText('破棄');
});
