// A text that was not applied is of what it was typed for, named as the case
// names it: it is shown in that field alone, wherever the field has moved,
// and written only by an edit in it or Enter. Where no field is left for it,
// Go back says so, and it is not asked about again (S11, #1775).

import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { wait } from './waits';

const hook = (page: Page) => page.evaluate(() => window.__assuranceForge!);
const revision = async (page: Page) => (await hook(page))?.revision;
const question = (page: Page) => page.getByRole('alertdialog');
const status = (page: Page) => page.getByTestId('status');
const canvas = (page: Page) => page.locator('.af-canvas-host');

/** From now on the core refuses each call of `method`, all but the first `after`; with `how` it does not answer it, or not yet; null for none. */
const failing = (page: Page, method: string | null, how: 'refused' | 'unanswered' | 'waits' = 'refused', after = 0) =>
  page.evaluate(([method, how, after]) => void Object.assign(window, { afFailing: { method, how, after } }), [method, how, after] as const);

/** How many calls of `method` the page has sent. */
const sent = (page: Page, method: string) => page.evaluate((method) => (window.__assuranceForgeSent ?? []).filter((call) => call.method === method).length, method);

async function opened(page: Page, sample: string) {
  await page.addInitScript(() => {
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (this: Worker, ...args: unknown[]) {
      const message = args[0] as { method?: string; args?: unknown[] } | null;
      const failing = (window as unknown as { afFailing?: { method: string | null; how: string; after: number } }).afFailing;
      if (message?.method === (window as unknown as { afLate?: string }).afLate) return void setTimeout(() => Reflect.apply(send, this, args), message?.method === 'open' ? 30_000 : 1000);
      if (!failing?.method || message?.method !== failing.method || (failing.after -= 1) >= 0) return Reflect.apply(send, this, args);
      if (failing.how === 'waits') return;
      // Refused, it is of an element there is not; not answered, it is a call there is not.
      const broken = failing.how === 'refused' ? { args: message.args!.map((each, at) => (at === 0 ? 'no-such' : each)) } : { method: 'noSuchCall' };
      return Reflect.apply(send, this, [{ ...message, ...broken }, ...args.slice(1)]);
    } as typeof send;
  });
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=${sample}&theme=light`);
  await expect.poll(() => revision(page)).toBe(1);
  await expect.poll(async () => (await hook(page)).viewport?.scale ?? null).not.toBeNull();
}

/** Clicks a node at its centre, as drawn. */
async function clickNode(page: Page, id: string) {
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const bounds = state.diagram!.diagram.nodes.find((each) => each.id === id)!.bounds;
  const view = state.viewport!;
  await page.mouse.click(box.x + (bounds.x + bounds.width / 2) * view.scale + view.offsetX, box.y + (bounds.y + bounds.height / 2) * view.scale + view.offsetY);
  await expect.poll(async () => (await hook(page)).selected).toBe(id);
}

async function choose(page: Page, id: string) {
  await clickNode(page, id);
  await expect(page.getByTestId('element-identifier')).toHaveValue(id);
}

/** Chooses a row of the Argument Navigator: the first is the top goal. */
async function chooseRow(page: Page, at: number) {
  await page.getByRole('tree', { name: 'Argument Navigator' }).getByRole('treeitem').nth(at).click();
  if (at === 0) await expect(page.getByTestId('element-identifier')).toHaveValue('G1');
  else await expect(page.getByTestId('element-identifier')).not.toHaveValue('G1');
}

async function undo(page: Page) {
  const before = (await revision(page))!;
  await canvas(page).focus();
  await page.keyboard.press('ControlOrMeta+z');
  await expect.poll(() => revision(page)).toBe(before + 1);
}

async function newCase(page: Page) {
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'New Case', exact: true }).click();
}

const goBack = (page: Page) => question(page).getByRole('button', { name: 'Go back' }).click();

/** Stops citing the first artifact, by the menu of its name. */
async function stopFirst(page: Page) {
  await page.locator('.af-text-property', { has: page.getByTestId('element-artifact-name') }).first().locator('.datum-field-label-action').click();
  await page.getByRole('menuitem', { name: 'Stop citing', exact: true }).click();
}

/** Sn1 cites the audit too, and then no longer the report it cited first: the audit's fields are where the report's were. */
async function auditAlone(page: Page) {
  await choose(page, 'Sn1');
  await page.getByTestId('cite-existing').click();
  await page.getByTestId('cite-filter').fill('audit');
  await page.getByTestId('cite-filter').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-artifact-name')).toHaveCount(2);
  await stopFirst(page);
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-artifact-name')).toHaveCount(1);
  await expect(page.getByTestId('element-artifact-name')).toHaveValue('Independent audit');
}

for (const answered of [false, true]) {
  test(`an artifact’s name ${answered ? 'refused' : 'not answered'} is never shown, or written, as another’s`, async ({ page }) => {
    await opened(page, 'evidence.sacm.xmi');
    await auditAlone(page);
    await failing(page, 'setEvidenceArtifact', answered ? 'refused' : 'unanswered');
    const names = page.getByTestId('element-artifact-name');
    await names.fill('Kept name');
    await names.press('Tab');
    await expect(names).toHaveAttribute('aria-invalid', 'true');
    await failing(page, null);
    await choose(page, 'Sn2');
    await undo(page);
    await choose(page, 'Sn1');
    await expect(names).toHaveCount(2);
    await expect(names.nth(0)).toHaveValue('Brake test report, issue 3');
    await expect(names.nth(1)).toHaveValue('Kept name');
    // Only passed through, neither is sent.
    const before = await revision(page);
    const calls = await sent(page, 'setEvidenceArtifact');
    for (const at of [0, 1]) {
      await names.nth(at).click();
      await page.keyboard.press('Tab');
    }
    await choose(page, 'Sn2');
    await choose(page, 'Sn1');
    await expect(names.nth(0)).toHaveValue('Brake test report, issue 3');
    await expect(names.nth(1)).toHaveValue('Kept name');
    expect(await sent(page, 'setEvidenceArtifact')).toBe(calls);
    // Enter sends it, to its own artifact.
    await names.nth(1).press('Enter');
    await expect.poll(() => revision(page)).toBe(before! + 1);
    expect(await sent(page, 'setEvidenceArtifact')).toBe(calls + 1);
    await choose(page, 'CE1');
    await expect(names).toHaveValue('Kept name');
  });
}

test('an artifact’s version not applied is found where its fields have moved', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await auditAlone(page);
  await failing(page, 'setEvidenceArtifact');
  const versions = page.getByTestId('element-version');
  await versions.fill('v-kept');
  await versions.press('Tab');
  await expect(versions).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await choose(page, 'Sn2');
  await undo(page);
  await newCase(page);
  await goBack(page);
  await expect(versions).toHaveCount(2);
  await expect(versions.nth(1)).toBeFocused();
  await expect(versions.nth(1)).toHaveValue('v-kept');
  await expect(versions.nth(0)).not.toHaveValue('v-kept');
});

test('a second location not applied is found where it is the only one', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await choose(page, 'Sn6');
  const locations = page.getByTestId('element-location');
  await expect(locations).toHaveCount(2);
  await page.getByTestId(/^stop-citing-/).first().click();
  await expect(locations).toHaveCount(1);
  await failing(page, 'setEvidenceLocation');
  await locations.fill('kept/review.md');
  await locations.press('Tab');
  await expect(locations).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await choose(page, 'Sn2');
  await undo(page);
  await newCase(page);
  await goBack(page);
  await expect(locations.nth(1)).toBeFocused();
  await expect(locations.nth(1)).toHaveValue('kept/review.md');
  await expect(locations.nth(0)).not.toHaveValue('kept/review.md');
});

test('a further description not applied is found where its number has changed', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi');
  await chooseRow(page, 0);
  await page.getByTestId('element-description-add').click();
  await page.getByTestId('element-description-3').fill('Third');
  await page.getByTestId('element-description-3').press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
  await page.locator('.af-text-property', { has: page.getByTestId('element-description-2') }).locator('.datum-field-label-action').click();
  await page.getByRole('menuitem', { name: 'Remove description 2', exact: true }).click();
  await expect.poll(() => revision(page)).toBe(3);
  await expect(page.getByTestId('element-description-2')).toHaveValue('Third');
  await failing(page, 'setDescriptionText');
  await page.getByTestId('element-description-2').fill('Third, kept');
  await page.getByTestId('element-description-2').press('Tab');
  await expect(page.getByTestId('element-description-2')).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await chooseRow(page, 1);
  await undo(page);
  await newCase(page);
  await goBack(page);
  await expect(page.getByTestId('element-description-3')).toBeFocused();
  await expect(page.getByTestId('element-description-3')).toHaveValue('Third, kept');
  await expect(page.getByTestId('element-description-2')).not.toHaveValue('Third, kept');
});

test('a new description not applied is gone back to, its set shown again', async ({ page }) => {
  await opened(page, 'oasc-ja.sacm.xmi');
  await chooseRow(page, 0);
  await failing(page, 'addDescription');
  await page.getByTestId('element-description-add').click();
  const added = page.getByTestId('element-description-new').getByRole('textbox');
  await added.fill('A new one');
  await added.press('Tab');
  await expect(added).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await chooseRow(page, 1);
  await newCase(page);
  await goBack(page);
  await expect(added).toBeFocused();
  await expect(added).toHaveValue('A new one');
  await expect(added).toHaveAccessibleDescription(/Error: /);
  await added.press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await expect(page.getByTestId('element-description-3')).toHaveValue('A new one');
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Save the changes/);
});

test('a line’s description not applied is not asked about once the line is gone', async ({ page }) => {
  await opened(page, 'sacm_example_core_argument.sacm.xmi');
  const box = (await page.locator('canvas.af-canvas').boundingBox())!;
  const state = await hook(page);
  const edge = state.diagram!.diagram.edges.find((each) => each.relationship === 'ae_1')!;
  const [a, b] = edge.points;
  const view = state.viewport!;
  await page.mouse.click(box.x + ((a!.x + b!.x) / 2) * view.scale + view.offsetX, box.y + ((a!.y + b!.y) / 2) * view.scale + view.offsetY);
  const description = page.getByTestId('line-description');
  await page.getByRole('button', { name: 'SACM relationship', exact: true }).click();
  await failing(page, 'setText');
  await description.fill('Kept of the line.');
  await description.press('Tab');
  await expect(description).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await clickNode(page, 'ev_1');
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
  await goBack(page);
  await expect(description).toBeFocused();
  await clickNode(page, 'ev_1');
  await canvas(page).focus();
  await page.keyboard.press('Delete');
  await expect.poll(() => revision(page)).toBe(2);
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Save the changes/);
  await page.keyboard.press('Escape');
  await expect(question(page)).toHaveCount(0);
  await undo(page);
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
});

test('a text of an artifact no longer cited is not asked about, until an Undo cites it again', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await auditAlone(page);
  await failing(page, 'setEvidenceArtifact');
  await page.getByTestId('element-version').fill('v-kept');
  await page.getByTestId('element-version').press('Tab');
  await expect(page.getByTestId('element-version')).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await stopFirst(page);
  await expect.poll(() => revision(page)).toBe(4);
  await choose(page, 'Sn2');
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Save the changes/);
  await page.keyboard.press('Escape');
  await expect(question(page)).toHaveCount(0);
  await undo(page);
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Open without the text that was not applied/);
  await goBack(page);
  await expect(page.getByTestId('element-version')).toBeFocused();
  await expect(page.getByTestId('element-version')).toHaveValue('v-kept');
});

test('where its field is only slow to come, Go back says it could not be shown, and it is asked about again', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await choose(page, 'G1');
  await failing(page, 'setText');
  await page.getByTestId('element-statement').fill('Kept.');
  await page.getByTestId('element-statement').press('Tab');
  await expect(page.getByTestId('element-statement')).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await choose(page, 'G2');
  await failing(page, 'element', 'waits');
  await newCase(page);
  await goBack(page);
  await expect(status(page)).toHaveText('The field of the text that was not applied could not be shown.', { timeout: wait(15_000) });
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName('Open without the text that was not applied?');
});

test('what was gone from one file is not taken to be gone from a later one of the same revision', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  const refuse = async () => {
    await choose(page, 'Sn2');
    await failing(page, 'setText');
    await page.getByTestId('element-statement').fill('Kept.');
    await page.getByTestId('element-statement').press('Tab');
    await expect(page.getByTestId('element-statement')).toHaveAttribute('aria-invalid', 'true');
    await failing(page, null);
  };
  const file = readFileSync(new URL('../../testdata/sacm/evidence.sacm.xmi', import.meta.url));
  const open = (name: string) => page.getByTestId('open-file').setInputFiles({ name, mimeType: 'application/xml', buffer: file });
  await refuse();
  await canvas(page).focus();
  await page.keyboard.press('Delete');
  await expect.poll(() => revision(page)).toBe(2);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Close', exact: true }).click();
  await question(page).getByRole('button', { name: 'Don’t save' }).click();
  await expect(page.getByTestId('element-identifier')).toHaveCount(0);
  // An open cancelled starts the core anew, and its revisions with it.
  await page.evaluate(() => void Object.assign(window, { afLate: 'open' }));
  await open('cancelled.sacm.xmi');
  await page.getByRole('button', { name: 'Cancel' }).first().click({ timeout: wait(6_000) });
  await page.evaluate(() => void Object.assign(window, { afLate: undefined }));
  await open('next.sacm.xmi');
  await expect.poll(() => revision(page)).toBe(1);
  await choose(page, 'G1');
  await page.getByTestId('element-name').fill('Changed');
  await page.getByTestId('element-name').press('Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await refuse();
  await choose(page, 'G1');
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Open without the text that was not applied and/);
});

test('a parameter’s definition is not asked about once the parameter is removed', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  const tab = (name: string) => page.getByRole('tab', { name, exact: true }).click();
  const statement = async (text: string, revised: number) => {
    await clickNode(page, 'G1');
    await tab('Element');
    await page.getByTestId('element-statement').fill(text);
    await page.getByTestId('element-statement').press('ControlOrMeta+Enter');
    await expect.poll(() => revision(page)).toBe(revised);
    await tab('Pattern');
  };
  await statement('Every {item} is checked.', 2);
  await page.getByTestId('pattern-parameter-action-0').click();
  await expect.poll(() => revision(page)).toBe(3);
  await failing(page, 'setTermText');
  await page.getByTestId('pattern-parameter-0').fill('Kept definition');
  await page.getByTestId('pattern-parameter-0').press('Tab');
  await expect(page.getByTestId('pattern-parameter-0')).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  await statement('Everything is checked.', 4);
  await expect(page.getByTestId('pattern-parameter-1')).toHaveValue('Kept definition');
  await page.getByTestId('pattern-parameter-action-1').click();
  await expect.poll(() => revision(page)).toBe(5);
  await newCase(page);
  await expect(question(page)).toHaveAccessibleName(/^Save the changes/);
});

for (const field of ['element-version', 'element-location']) {
  test(`a text refused in ${field} is not that of evidence cited later, where what an earlier one made was undone before it was read`, async ({ page }) => {
    await opened(page, 'evidence.sacm.xmi');
    await choose(page, 'Sn7');
    await page.evaluate(() => void Object.assign(window, { afLate: 'evidence' }));
    const first = page.getByTestId(field === 'element-version' ? 'element-artifact-name' : field);
    await first.fill('First');
    await first.press('Enter');
    await expect.poll(() => revision(page)).toBe(2);
    await undo(page);
    await failing(page, field === 'element-version' ? 'setEvidenceArtifact' : 'setEvidenceLocation');
    const text = page.getByTestId(field);
    await text.fill('V-KEPT');
    await text.press('Enter');
    await expect(text).toHaveAttribute('aria-invalid', 'true');
    await failing(page, null);
    await page.getByTestId('cite-existing').click();
    await page.getByTestId('cite-filter').fill(field === 'element-version' ? 'audit' : 'Field data');
    await page.getByTestId('cite-filter').press('Enter');
    await expect.poll(() => revision(page)).toBe(4);
    await expect(page.getByTestId(field === 'element-version' ? 'element-covers' : 'location-shared')).toHaveCount(1);
    await expect(text).not.toHaveValue('V-KEPT');
    await expect(text).not.toHaveAttribute('aria-invalid', 'true');
  });
}

test('a second text for an artifact still to be made fails: what is typed on goes to its own field', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await choose(page, 'Sn7');
  // Both are answered before the evidence is read again.
  await page.evaluate(() => void Object.assign(window, { afLate: 'evidence' }));
  await failing(page, 'setEvidenceArtifact', 'refused', 1);
  await page.getByTestId('element-artifact-name').fill('Expert report');
  await page.keyboard.press('Tab');
  await page.getByTestId('element-version').focus();
  await page.keyboard.type('v9');
  await page.getByTestId('element-owner').focus();
  await page.keyboard.type('Own', { delay: 60 });
  await expect.poll(() => revision(page)).toBe(2);
  await page.keyboard.type('e', { delay: 60 });
  // Read: the artifact is there.
  await expect(page.getByTestId('element-covers')).toHaveCount(1);
  await page.keyboard.type('r');
  await expect(page.getByTestId('element-owner')).toBeFocused();
  await expect(page.getByTestId('element-owner')).toHaveValue('Owner');
  await expect(page.getByTestId('element-artifact-name')).toHaveValue('Expert report');
  await expect(page.getByTestId('element-version')).toHaveValue('v9');
  await expect(page.getByTestId('element-version')).toHaveAttribute('aria-invalid', 'true');
});

test('a version emptied and refused in the page itself is asked about as the tab is closed', async ({ page }) => {
  await opened(page, 'assurance-forge-braking-example.sacm.xmi');
  await page.getByRole('button', { name: 'Evidence', exact: true }).click();
  const row = page.getByRole('grid', { name: 'Evidence' }).locator('tbody tr[data-id="Sn1"]');
  await row.evaluate((element) => element.scrollIntoView({ block: 'center' }));
  await row.click();
  const covered = page.getByTestId('covered-version').first();
  await covered.fill('');
  const asked = await page.evaluate(() => {
    const event = new Event('beforeunload', { cancelable: true });
    window.dispatchEvent(event);
    return event.defaultPrevented;
  });
  expect(asked).toBe(true);
  await expect(covered).toHaveAttribute('aria-invalid', 'true');
});

test('a parameter’s definition not applied is found where its row has moved', async ({ page }) => {
  await opened(page, 'pattern-file.sacm.xmi');
  await page.getByRole('tab', { name: 'Pattern', exact: true }).click();
  const first = page.getByTestId('pattern-parameter-0');
  await expect(page.getByTestId('pattern-parameter-row-0')).toContainText('{command}');
  await failing(page, 'setTermText');
  await first.fill('Kept definition');
  await first.press('Tab');
  await expect(first).toHaveAttribute('aria-invalid', 'true');
  await failing(page, null);
  // A token used before it, in the top goal's statement, takes the first row.
  await clickNode(page, 'G1');
  await page.getByRole('tab', { name: 'Element', exact: true }).click();
  const statement = page.getByTestId('element-statement');
  await statement.fill(`{zero} before ${await statement.inputValue()}`);
  await statement.press('ControlOrMeta+Enter');
  await expect.poll(() => revision(page)).toBe(2);
  await newCase(page);
  await goBack(page);
  const second = page.getByTestId('pattern-parameter-1');
  await expect(second).toBeFocused();
  await expect(second).toHaveValue('Kept definition');
  await expect(page.getByTestId('pattern-parameter-row-1')).toContainText('{command}');
});

test('a text not answered is not sent by its field being clicked in and left, only by an edit in it or Enter', async ({ page }) => {
  await opened(page, 'evidence.sacm.xmi');
  await choose(page, 'G1');
  const statement = page.getByTestId('element-statement');
  await failing(page, 'setText', 'unanswered');
  await statement.fill('Not answered.');
  await statement.press('Tab');
  await failing(page, null);
  await choose(page, 'G2');
  await choose(page, 'G1');
  await expect(statement).toHaveValue('Not answered.');
  // No save has it, so it says so.
  await expect(statement).toHaveAttribute('aria-invalid', 'true');
  await expect(statement).toHaveAccessibleDescription(/Error: The text could not be applied: the application did not answer\./);
  await statement.click();
  await page.keyboard.press('Tab');
  await choose(page, 'G2');
  await choose(page, 'G1');
  await expect(statement).toHaveValue('Not answered.');
  expect(await sent(page, 'setText')).toBe(1);
  await statement.press('End');
  await statement.pressSequentially(' Edited.');
  await statement.press('Tab');
  await expect.poll(() => revision(page)).toBe(2);
});
