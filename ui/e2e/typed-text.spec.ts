// Text typed in Element Properties and not yet applied is kept when the
// window narrows (#1251): DATUM's Workspace draws its panels anew when the
// width changes its tier, as zooming does too, and the field goes with the
// focus in it. Where the panel goes, what was typed is applied once, as when
// the field is left; where it is drawn anew, the typing goes on in the new
// field. Never in another file.

import { expect, test, type Page } from '@playwright/test';
import { holdWorkerQueue } from './holdWorkerQueue';
import { showLanguage } from './language-switch';
import { readFileSync } from 'node:fs';
import { wait } from './waits';

const ENGLISH_ONLY = 'languages-en.sacm.xmi';
const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const resize = (page: Page, width: number) => page.setViewportSize({ width, height: 900 });

/** Selects a node by a click on its centre, as drawn. */
async function pick(page: Page, id: string) {
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((node) => node.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

async function selected(page: Page, sample: string, id: string, language: 'en' | 'ja' = 'en', more = '') {
  await resize(page, 1280);
  await page.goto(`/?sample=${sample}&lang=${language}${more}`);
  // Longer than the default: with `slowOpen` this open is slowed down too.
  await expect.poll(() => revision(page), { timeout: wait(20_000) }).toBe(1);
  await pick(page, id);
}

/** Types ` DRAFT` at the end of a field, the focus left in it, and answers the whole text. */
async function typeAtEnd(page: Page, testId: string) {
  const field = page.getByTestId(testId);
  await field.click();
  await field.press('ControlOrMeta+End');
  await field.press('End');
  await page.keyboard.type(' DRAFT');
  await expect(field).toHaveValue(/ DRAFT$/);
  await expect(field).toBeFocused();
  return field.inputValue();
}

/** The window narrowed, which takes the panel away, and widened again. */
async function narrowAndWiden(page: Page, testId: string) {
  await resize(page, 640);
  await expect(page.getByTestId(testId)).toHaveCount(0);
  await expect.poll(() => revision(page)).toBe(2);
  await resize(page, 1280);
}

for (const field of ['element-statement', 'element-name']) {
  test(`${field}: what is typed is applied once when the window narrows, and is there when it widens`, async ({ page }) => {
    await selected(page, 'prechecks.sacm.xmi', 'G3');
    const text = await typeAtEnd(page, field);
    expect(await revision(page)).toBe(1);
    await narrowAndWiden(page, field);
    await expect(page.getByTestId(field)).toHaveValue(text);
    expect(await revision(page)).toBe(2);
  });
}

for (const field of ['element-statement', 'element-name']) {
  test(`${field}: typing goes on across a width that draws the panel anew, and is one text, applied on leaving or put back by Escape`, async ({ page }) => {
    await selected(page, 'prechecks.sacm.xmi', 'G3');
    const stored = await page.getByTestId(field).inputValue();
    const text = await typeAtEnd(page, field);
    // The caret before what was typed: it stays there too.
    for (let step = 0; step < ' DRAFT'.length; step += 1) await page.keyboard.press('ArrowLeft');
    await page.getByTestId(field).evaluate((element) => element.setAttribute('data-before', ''));
    await page.setViewportSize({ width: 1000, height: 900 });
    await page.keyboard.type(' one two three');
    await expect(page.locator('[data-before]')).toHaveCount(0);
    await expect(page.getByTestId(field)).toBeFocused();
    const whole = text.replace(/ DRAFT$/, ' one two three DRAFT');
    await expect(page.getByTestId(field)).toHaveValue(whole);
    expect(await revision(page)).toBe(1);
    await page.keyboard.press('Escape');
    await expect(page.getByTestId(field)).toHaveValue(stored);
    await page.getByTestId(field).fill(whole);
    await page.getByTestId(field).press('Tab');
    await expect.poll(() => revision(page)).toBe(2);
    await expect(page.getByTestId(field)).toHaveValue(whole);
  });
}

test('a name drawn anew with its language keeps both, not applied', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1', 'ja');
  await showLanguage(page, 'JA');
  await page.getByTestId('element-name-replace').click();
  const name = page.getByTestId('element-name');
  await name.fill('制動');
  await page.setViewportSize({ width: 1000, height: 900 });
  await page.keyboard.type('は安全');
  await expect(name).toHaveValue('制動は安全');
  await expect(name).toHaveAttribute('lang', 'ja');
  expect(await revision(page)).toBe(1);
  await name.press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(name).toHaveValue('制動は安全');
});

test('a name with its language is applied with it, once', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1', 'ja');
  await showLanguage(page, 'JA');
  await page.getByTestId('element-name-replace').click();
  const name = page.getByTestId('element-name');
  await name.fill('制動は十分に安全である');
  expect(await revision(page)).toBe(1);
  await narrowAndWiden(page, 'element-name');
  await expect(name).toHaveValue('制動は十分に安全である');
  await expect(name).toHaveAttribute('lang', 'ja');
  expect(await revision(page)).toBe(2);
});

test('a text put back with Escape is not applied when the window narrows', async ({ page }) => {
  await selected(page, 'prechecks.sacm.xmi', 'G3');
  await typeAtEnd(page, 'element-statement');
  await page.keyboard.press('Escape');
  await resize(page, 640);
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await resize(page, 1280);
  await expect(page.getByTestId('element-statement')).not.toHaveValue(/DRAFT/);
  expect(await revision(page)).toBe(1);
});

/** The English case again under another name, so it holds a G1 a text could be written to. */
async function openNext(page: Page) {
  const buffer = readFileSync(new URL(`../../testdata/sacm/${ENGLISH_ONLY}`, import.meta.url));
  await page.getByTestId('open-file').setInputFiles({ name: 'next.sacm.xmi', mimeType: 'application/xml', buffer });
}

const unsaved = (page: Page) => page.getByRole('alertdialog');

const sent = (page: Page, from = 0) => page.evaluate((at) => (window.__assuranceForgeSent ?? []).slice(at).map((call) => call.method), from);

test('text typed in one file is asked about before the next opens, and never applied to that', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1');
  await typeAtEnd(page, 'element-statement');
  await openNext(page);
  await unsaved(page).getByRole('button', { name: 'Don’t save' }).click();
  // Once: the text was sent before it was asked.
  await expect(unsaved(page)).toHaveCount(0);
  await expect(page.getByText('next.sacm.xmi').first()).toBeVisible();
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await pick(page, 'G1');
  await expect(page.getByTestId('element-statement')).not.toHaveValue(/DRAFT/);
  const methods = await sent(page);
  expect(methods.filter((method) => method === 'setText')).toHaveLength(1);
  expect(methods.indexOf('setText')).toBeLessThan(methods.lastIndexOf('open'));
});

test('a file dropped while a text is typed asks about it, and Cancel keeps it', async ({ page }) => {
  await selected(page, ENGLISH_ONLY, 'G1');
  const text = await typeAtEnd(page, 'element-statement');
  await page.evaluate(() => {
    const data = new DataTransfer();
    data.items.add(new File(['<x/>'], 'other.sacm'));
    document.querySelector('.af-canvas-host')!.dispatchEvent(new DragEvent('drop', { bubbles: true, cancelable: true, dataTransfer: data }));
  });
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('element-statement')).toHaveValue(text);
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('modified')).toHaveText('Case not saved');
});

test('text typed while the next file is still being read is asked about before that opens', async ({ page }) => {
  let give = () => undefined as void;
  const read = new Promise<void>((resolve) => (give = resolve));
  await page.route(/assurance-forge-braking-example/, async (route) => {
    await read;
    await route.continue();
  });
  await selected(page, ENGLISH_ONLY, 'G1');
  await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Explore an example' }).click();
  const text = await typeAtEnd(page, 'element-statement');
  await expect(unsaved(page)).toHaveCount(0);
  give();
  await unsaved(page).getByRole('button', { name: 'Cancel' }).click();
  await expect(page.getByTestId('element-statement')).toHaveValue(text);
  // The case is as before: it can be edited, and the example chosen again.
  await typeAtEnd(page, 'element-statement');
  await page.keyboard.press('Tab');
  await expect.poll(() => revision(page)).toBe(3);
  await page.getByRole('menuitem', { name: 'Help', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Explore an example' }).click();
  await unsaved(page).getByRole('button', { name: 'Don’t save' }).click();
  await expect(page.getByText('assurance-forge-braking-example').first()).toBeVisible();
});

test('text typed is not applied to a file still being opened, which the core holds before the page shows it', async ({ page }) => {
  test.slow();
  await selected(page, ENGLISH_ONLY, 'G1', 'en', '&slowOpen=1200');
  const before = (await sent(page)).length;
  await openNext(page);
  await expect.poll(() => sent(page, before), { intervals: [10] }).toContain('open');
  await typeAtEnd(page, 'element-statement');
  await resize(page, 640);
  await expect(page.getByTestId('element-statement')).toHaveCount(0);
  await expect(page.getByText('next.sacm.xmi').first()).toBeAttached({ timeout: wait(20_000) });
  expect(await sent(page)).not.toContain('setText');
});

// Prose the core refuses stays in its field for the user to change, also
// where the panel closes and is opened again (#1262).
for (const [when, through] of [
  ['refused, and then the panel closes', async (page: Page) => page.keyboard.press('Tab')],
  ['refused as the panel closes', async () => undefined],
] as const) {
  test(`prose ${when}: it is in its field again, still marked, and not sent again`, async ({ page }) => {
    // Each text goes to the core as of a kind it has not, which it refuses.
    await page.addInitScript(() => {
      const send = Worker.prototype.postMessage;
      Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
        const message = args[0] as { method?: string; args?: unknown[] } | null;
        if (message?.method !== 'setText') return Reflect.apply(send, this, args);
        return Reflect.apply(send, this, [{ ...message, args: ['no-such-element', ...message.args!.slice(1)] }, ...args.slice(1)]);
      } as typeof send;
    });
    await selected(page, 'prechecks.sacm.xmi', 'G3');
    const statement = page.getByTestId('element-statement');
    const text = await typeAtEnd(page, 'element-statement');
    await through(page);
    await resize(page, 640);
    await expect(statement).toHaveCount(0);
    await expect.poll(async () => (await sent(page)).filter((method) => method === 'setText')).toHaveLength(1);
    await resize(page, 1280);
    await expect(statement).toHaveValue(text);
    await expect(statement).toHaveAttribute('aria-invalid', 'true');
    expect(await revision(page)).toBe(1);
    // Put back, it is the element's text, also after another round.
    await statement.press('Escape');
    await expect(statement).not.toHaveValue(/DRAFT/);
    await resize(page, 640);
    await expect(statement).toHaveCount(0);
    await resize(page, 1280);
    await expect(statement).not.toHaveValue(/DRAFT/);
    expect((await sent(page)).filter((method) => method === 'setText')).toHaveLength(1);
  });
}

// Sent, and the panel drawn anew before the answer: typing goes on from
// what was sent, and does not take it back (#1262).
test('a text sent and not yet answered is in the field drawn anew, and what is typed next adds to it', async ({ page }) => {
  test.slow();
  await selected(page, 'prechecks.sacm.xmi', 'G3', 'en', '&slowTexts=2500');
  const name = page.getByTestId('element-name');
  const text = await typeAtEnd(page, 'element-name');
  await name.evaluate((element) => element.setAttribute('data-before', ''));
  const release = await holdWorkerQueue(page, 'setText');
  await name.press('Enter');
  await resize(page, 1000);
  await expect(page.locator('[data-before]')).toHaveCount(0);
  await expect(name).toHaveValue(text);
  await name.click();
  await name.press('End');
  await page.keyboard.type(' MORE');
  expect(await revision(page)).toBe(1);
  await release();
  await expect.poll(() => revision(page), { timeout: wait(10_000) }).toBe(2);
  await expect(name).toHaveValue(`${text} MORE`);
  await name.press('Enter');
  await expect.poll(() => revision(page), { timeout: wait(10_000) }).toBe(3);
  await expect(name).toHaveValue(`${text} MORE`);
});

// Two names sent, the second refused before the first is answered: the
// field keeps the second, marked (#1300), and Escape shows the first, still
// on its way, never the name before both (#1271). The core answers in the order sent; the page here hears the
// first answer only when the test lets it, and the second name goes to the
// core as of an element it has not, which it refuses.
test('a name refused while the one before it is on its way: it stays, marked, and Escape shows that one, not the name before both', async ({ page }) => {
  await page.addInitScript(() => {
    const names: number[] = [];
    let release: (() => void) | null = null;
    const w = window as unknown as { __released?: () => void; __heard?: number[] };
    w.__heard = [];
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { id?: number; method?: string; args?: unknown[] } | null;
      if (message?.method !== 'setText' || message.args?.[1] !== 'name') return Reflect.apply(send, this, args);
      names.push(message.id!);
      if (names.length !== 2) return Reflect.apply(send, this, args);
      return Reflect.apply(send, this, [{ ...message, args: ['no-such-element', ...message.args.slice(1)] }, ...args.slice(1)]);
    } as typeof send;
    const handler = Object.getOwnPropertyDescriptor(Worker.prototype, 'onmessage')!;
    Object.defineProperty(Worker.prototype, 'onmessage', {
      ...handler,
      set(this: Worker, listen: ((event: MessageEvent) => void) | null) {
        handler.set!.call(
          this,
          listen &&
            ((event: MessageEvent) => {
              const id = (event.data as { id?: number } | null)?.id;
              if (id !== undefined && id === names[0]) {
                release = () => listen.call(this, event);
                w.__released = () => release?.();
                return;
              }
              if (id !== undefined && names.includes(id)) w.__heard!.push(id);
              listen.call(this, event);
            }),
        );
      },
    });
  });
  await selected(page, 'prechecks.sacm.xmi', 'G3', 'ja');
  await showLanguage(page, 'EN');
  const name = page.getByTestId('element-name');
  await expect(name).toHaveValue('G3');
  for (const text of ['G3 first', 'G3 second']) {
    await name.fill(text);
    await name.press('Enter');
  }
  // The second is refused, and stays to be corrected, marked (#1300); the
  // first is still on its way, and Escape shows it, not the name before both.
  await expect.poll(() => page.evaluate(() => (window as unknown as { __heard: number[] }).__heard.length), { timeout: wait(10_000) }).toBe(1);
  await expect(name).toHaveValue('G3 second');
  await expect(name).toHaveAttribute('aria-invalid', 'true');
  await name.press('Escape');
  await expect(name).toHaveValue('G3 first');
  await expect(name).not.toHaveAttribute('aria-invalid');
  expect(await revision(page)).toBe(1);
  // The first applied: it stays, and is the name of the revision it made.
  await page.evaluate(() => (window as unknown as { __released: () => void }).__released());
  await expect.poll(() => revision(page), { timeout: wait(10_000) }).toBe(2);
  await expect(name).toHaveValue('G3 first');
});
