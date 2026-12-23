// The switch of the language Element Properties shows its texts in (#1454).

import { expect, type Page } from '@playwright/test';

/** The switch's choice `code`, as "EN" or "JA". */
export const languageRadio = (page: Page, code: string) => page.getByTestId('language-switch').getByRole('radio', { name: new RegExp(`^${code}\\b`) });

/** Shows Element Properties' texts in the language `code`. */
export async function showLanguage(page: Page, code: string) {
  await languageRadio(page, code).check();
  await expect(languageRadio(page, code)).toBeChecked();
}
