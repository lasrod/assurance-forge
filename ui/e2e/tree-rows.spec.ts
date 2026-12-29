// A tree row is one line (#1908): a name too long for the dock is cut, and its
// identifier or kind stays beside it, where DATUM 0.6.5 would put it on a line
// of its own under a name still cut.

import { expect, test } from '@playwright/test';

test('a long name and what stands after it share one line in both trees', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi&lang=en');
  await expect.poll(async () => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
  for (const name of ['Case Explorer', 'Argument Navigator']) {
    const rows = await page
      .getByRole('tree', { name })
      .getByRole('treeitem')
      .evaluateAll((all) =>
        all.map((row) => {
          const label = row.querySelector('.datum-list-item-label')!;
          const meta = row.querySelector('.datum-list-item-meta');
          return {
            cut: label.scrollWidth > label.clientWidth,
            height: row.getBoundingClientRect().height,
            under: meta !== null && meta.getBoundingClientRect().top >= label.getBoundingClientRect().bottom,
          };
        }),
      );
    expect(new Set(rows.map((row) => row.height)).size, name).toBe(1);
    expect(rows.some((row) => row.under), name).toBe(false);
    // The Navigator has a name too long for the dock: what is held here is not a tree of short names.
    if (name === 'Argument Navigator') expect(rows.some((row) => row.cut)).toBe(true);
  }
});
