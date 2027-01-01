import { expect, test, type Page } from '@playwright/test';

async function toggle(page: Page, hidden: boolean) {
  await page.getByRole('menuitem', { name: 'View', exact: true }).click();
  const choice = page.getByRole('menuitemcheckbox', { name: 'Hide recent files' });
  await expect(choice).toHaveAttribute('aria-checked', String(hidden));
  await choice.press('Enter');
  await page.keyboard.press('Escape');
}

test('a presenter can hide both lists, reload, and reopen the saved copy afterwards (#1899)', async ({ page }) => {
  const sample = 'sample.sacm.xmi';
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/' + sample);
  await expect(page).toHaveTitle(sample + ' – Assurance Forge');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Open Recent' }).click();
  await expect(page.getByRole('menuitem', { name: sample })).toBeVisible();
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  await toggle(page, false);

  await page.addInitScript(() => {
    new MutationObserver((records) => {
      for (const record of records) {
        for (const node of record.addedNodes) {
          if (node.textContent?.includes('sample.sacm.xmi')) document.documentElement.dataset.exposed = 'true';
        }
      }
    }).observe(document, { childList: true, subtree: true });
  });
  await page.reload();
  await expect(page.getByTestId('welcome')).toBeVisible();
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  const recent = page.getByRole('menuitem', { name: 'Open Recent' });
  await expect(recent).toHaveAttribute('aria-disabled', 'true');
  await expect(recent).toHaveAccessibleDescription(/Hide recent files/);
  await expect(page.locator('html')).not.toHaveAttribute('data-exposed', 'true');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Explore an example' }).click();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.diagram?.architecture)).toBe(true);
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Close', exact: true }).click();
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByRole('listbox', { name: 'Recent files' })).toHaveCount(0);
  await toggle(page, true);
  await expect(page.getByRole('option')).toHaveCount(2);
  await page.getByRole('option', { name: new RegExp(sample) }).click();
  await expect(page).toHaveTitle(sample + ' – Assurance Forge');
});

test('a blocked preference write still hides the list and warns the presenter', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/sample.sacm.xmi');
  await expect(page).toHaveTitle('sample.sacm.xmi – Assurance Forge');
  await page.getByRole('menuitem', { name: 'File', exact: true }).click();
  await page.getByRole('menuitem', { name: 'Close', exact: true }).click();
  const list = page.getByRole('listbox', { name: 'Recent files' });
  await expect(list).toBeVisible();
  await page.evaluate(() => {
    const write = Storage.prototype.setItem;
    Storage.prototype.setItem = function (key, value) {
      if (key === 'assurance-forge.hide-recent.v1') throw new DOMException('Full', 'QuotaExceededError');
      write.call(this, key, value);
    };
  });
  await toggle(page, false);
  await expect(list).toHaveCount(0);
  await expect(page.getByText(/Could not save the choice/)).toBeVisible();
});
