// Guidelines assessed one by one (#1397, L6c): one that could not be judged
// is listed under its pass with what stopped it, counts in the Overview and
// the Review tab, and is never said as nothing found; the rest of the pass
// is marked, and its assessment removed, from the pass's row.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';

const SHOTS = 'test-results/assessments';
const status = (page: Page) => page.getByTestId('status');
const wording = (page: Page) => page.locator('[data-testid="element-review-pass"][data-pass="wording"]');
const standing = (page: Page) => wording(page).getByTestId('element-review-pass-standing');

async function sample(page: Page, language: 'en' | 'ja', width: number) {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto(`/?sample=prechecks.sacm.xmi&theme=light&lang=${language}`);
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision ?? null)).toBe(1);
  await page.getByRole('tree', { name: /Argument Navigator|論証ナビゲーター/ }).getByRole('treeitem', { name: /\bG3( ?[,、]|$)/ }).first().click();
  await page.setViewportSize({ width, height: 900 });
  await expect(wording(page)).toBeVisible();
}

/** G3 selected, with CL.1 and CL.5 of its wording pass not judged and CL.2 nothing found, by an agent. */
async function opened(page: Page, language: 'en' | 'ja' = 'en', width = 1280, change: (report: any) => void = () => {}) { // eslint-disable-line @typescript-eslint/no-explicit-any
  await sample(page, 'en', 1280);
  await wording(page).getByTestId('element-review-pass-mark').click();
  await expect(wording(page).getByTestId('element-review-pass-unmark')).toBeVisible();
  const download = page.waitForEvent('download');
  await page.getByRole('menuitem', { name: 'Review', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Save Review', exact: true }).click();
  const report = JSON.parse(readFileSync(await (await download).path(), 'utf-8'));
  const [mark] = report.marks;
  report.marks = [];
  report.snapshots = [{
    node: mark.node, profile: 'claim_review', sccgVersion: mark.sccgVersion, digest: 'a'.repeat(64),
    packageAvailability: {
      SELECTED_CLAIM: { state: 'available' },
      DIRECT_CONTEXT: { state: 'partial', omitted: { context_elements: 11 } },
      ...Object.fromEntries(['PARENT', 'CHILDREN', 'STRATEGY', 'INHERITED_CONTEXT', 'EVIDENCE_PATH', 'CONFIDENCE_OF', 'CHALLENGES', 'SIBLING_CLAIMS',
        'EVIDENCE_ITEM', 'EVIDENCE_BASIS', 'PROJECT_GLOSSARY', 'STANDARD_LINKS', 'CHANGE_HISTORY'].map((id) => [id, { state: 'empty' }])),
    },
  }];
  const assessed = (guideline: string, code: string, cannotJudge?: object) => ({ ...mark, guideline, code, client: 'claude-code', ...(cannotJudge && { cannotJudge }) });
  report.assessments = [
    assessed('CL.1', 'cannot_judge', { package: 'DIRECT_CONTEXT', reason: 'The packet lists 20 of the 31 contexts.' }),
    assessed('CL.2', 'no_finding'),
    assessed('CL.5', 'cannot_judge', { package: 'DIRECT_CONTEXT', reason: 'The scope is unclear.' }),
  ];
  change(report);
  await sample(page, language, width);
  await page.getByTestId('open-review-file').setInputFiles({ name: 'prechecks.review.json', mimeType: 'application/json', buffer: Buffer.from(JSON.stringify(report)) });
  await expect(wording(page).getByTestId('pass-not-judged')).toBeVisible();
}

test('a guideline that could not be judged is under its pass, and never reads as nothing found', async ({ page }) => {
  await opened(page);
  await expect(standing(page)).toContainText(/^2 could not be judged · 3 of \d+ assessed/);
  const items = wording(page).getByTestId('pass-not-judged').getByRole('listitem');
  await expect(items).toHaveCount(2);
  await expect(items.first()).toContainText('CL.1');
  await expect(items.first().getByTestId('pass-stopped')).toHaveText('Direct context');
  await expect(items.first()).toContainText('The packet lists 20 of the 31 contexts.');
  await wording(page).scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${SHOTS}/pass-en.png` });

  // Removed, the focus goes to the one left, and the guideline is not assessed.
  await items.first().getByRole('button', { name: 'Remove: CL.1 could not be judged' }).focus();
  await page.keyboard.press('Enter');
  await expect(items).toHaveCount(1);
  await expect(items.first().getByRole('button', { name: 'Remove: CL.5 could not be judged' })).toBeFocused();
  await expect(status(page)).toHaveText(/^CL\.1 of .*G3.* is no longer assessed\.$/);
  await expect(standing(page)).toContainText(/^1 could not be judged · 2 of \d+ assessed/);

  // The rest marked: still not said as nothing found, and the assessment is held.
  await wording(page).getByRole('button', { name: 'Mark the rest nothing found: ' }).click();
  await expect(standing(page)).toHaveText(/^1 could not be judged · nothing else found/);
  await expect(status(page)).toHaveText(/^Wording of .*G3.*: 1 could not be judged, nothing else found\.$/);
  await expect(wording(page).getByRole('button', { name: /^Remove mark: / })).toBeFocused();
  await expect(items.first().getByRole('button', { name: /^Remove: / })).toHaveAttribute('aria-disabled', 'true');
  await wording(page).getByRole('button', { name: /^Remove mark: / }).click();
  await expect(standing(page)).toContainText(/^1 could not be judged · 2 of \d+ assessed/);
});

test('a pass assessed in part is set back from its row, no name covered in a narrow panel', async ({ page }) => {
  await opened(page);
  // The commands never over the pass's name, with wide text spacing too (WCAG 1.4.12).
  await page.addStyleTag({ content: '* { letter-spacing: 0.12em !important; word-spacing: 0.16em !important; line-height: 1.5 !important; }' });
  for (const row of await page.getByTestId('element-review-pass').all()) {
    const name = await row.getByTestId('element-review-pass-name').boundingBox();
    for (const button of await row.locator('[data-pass-command]').all()) {
      const at = await button.boundingBox();
      expect(at!.x >= name!.x + name!.width || at!.y >= name!.y + name!.height, await button.innerText()).toBe(true);
    }
  }
  await page.screenshot({ path: `${SHOTS}/spacing-en.png` });
  await wording(page).getByRole('button', { name: 'Remove result: Wording' }).click();
  await expect(standing(page)).toHaveText('Not reviewed');
  await expect(wording(page).getByRole('button', { name: 'Mark nothing found: Wording' })).toBeFocused();
});

test('the Overview and the Checked filter count it, and lead to it', async ({ page }) => {
  await opened(page);
  await page.getByRole('tab', { name: /^Review( \(\d+\))?$/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^Review( \(\d+\))?$/ })).filter({ visible: true }).first().click();
  await page.getByTestId('review-panel').getByRole('radio', { name: /^Checked / }).click();
  await expect(page.getByTestId('review-coverage')).toContainText('elements with guidelines not judged: 1');
  const row = page.getByTestId('review-panel').getByRole('option', { name: /G3/ });
  await expect(row).toContainText('2 guidelines not judged');
  await row.click();
  await expect(page.getByTestId('review-checked')).toContainText('CL.1 could not be judged');
  const availability = page.getByTestId('review-availability');
  await availability.locator('summary').click();
  await expect(availability).toContainText('Direct context · Partial (context_elements × 11)');
  await expect(availability.getByRole('listitem')).toHaveCount(15);
  await expect(availability).toContainText('Challenges · Empty');
  await page.screenshot({ path: `${SHOTS}/checked-en.png` });

  await page.getByRole('radio', { name: 'Overview', exact: true }).check();
  const part = page.locator('section[aria-labelledby="overview-review"]');
  await expect(part.getByRole('heading', { name: 'Guidelines not judged' })).toBeVisible();
  await part.scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${SHOTS}/overview-en.png` });
});

for (const [language, said, none] of [['en', /judged on different data/i, 'no current pass'], ['ja', /異なるデータで判定/, '現在のパスなし']] as const) {
  test(`passes judged on different data are said so, each packet with its passes (${language})`, async ({ page }) => {
    await opened(page, language, 1280, (report) => {
      const [first] = report.snapshots;
      first.number = 1;
      report.snapshots.push({ ...first, number: 2, digest: 'b'.repeat(64) }, { ...first, number: 3, digest: 'c'.repeat(64) });
      for (const each of report.assessments) each.packet = 1;
      const mark = { ...report.assessments[1], pass: 'structure', packet: 2 };
      delete mark.guideline;
      delete mark.code;
      report.marks = [mark];
    });
    await page.getByRole('tab', { name: /^(Review|レビュー)( \(\d+\))?$/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^(Review|レビュー)( \(\d+\))?$/ })).filter({ visible: true }).first().click();
    const panel = page.getByTestId('review-panel');
    await panel.getByRole('radio', { name: /^(Checked|確認済み|チェック済み) / }).click();
    const row = panel.getByRole('option', { name: /G3/ });
    await expect(row).toContainText(said);
    // Nothing is stale by it.
    await expect(row).not.toContainText(/element changed since|その後に要素が変更/);
    await row.click();
    await expect(page.getByTestId('review-different-data')).toContainText(said);
    const packets = page.getByTestId('review-availability').locator('summary');
    await expect(packets).toHaveCount(3);
    for (const [index, name] of ['Wording', 'Structure', none].entries()) await expect(packets.nth(index)).toContainText(new RegExp(` · ${name} · SCCG [\\d.]+$`));
    await page.screenshot({ path: `${SHOTS}/different-data-${language}.png` });
    await page.getByTestId('review-different-data-tip').click();
    await page.screenshot({ path: `${SHOTS}/different-data-tip-${language}.png` });
  });
}

test('in Japanese it is read without scrolling sideways', async ({ page }) => {
  await opened(page, 'ja');
  await expect(standing(page)).toContainText('判定できず 2 件');
  await wording(page).scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${SHOTS}/pass-ja.png` });
  const section = page.getByTestId('element-review');
  const box = await section.evaluate((at) => [at.scrollWidth, at.clientWidth]);
  expect(box[0]).toBeLessThanOrEqual(box[1]);
});
