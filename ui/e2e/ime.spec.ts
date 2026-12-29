// Some input methods signal composition only by key code 229 on the
// last key. F10 converts Japanese text to half-width Latin characters.
import { expect, test } from '@playwright/test';

for (const key of ['Escape', 'F10', 's', 'Enter']) {
  test(`an input method's ${key} leaves the first claim in its field`, async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /^New case/ }).click();
    const claim = page.getByTestId('element-statement');
    await expect(claim).toBeFocused();
    await claim.fill('安全です');
    const handled = await claim.evaluate((field, key) => {
      const event = new KeyboardEvent('keydown', {
        key, keyCode: 229, ctrlKey: key === 's' || key === 'Enter', bubbles: true, cancelable: true,
      });
      return !field.dispatchEvent(event);
    }, key);
    expect(handled).toBe(false);
    await expect(claim).toBeFocused();
    await expect(claim).toHaveValue('安全です');
    await claim.press('Escape');
    await expect(claim).toHaveValue('');
  });
}
