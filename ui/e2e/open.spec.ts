import { expect, test, type Page } from '@playwright/test';

async function drawn(page: Page) {
  return page.evaluate(() => window.__assuranceForge);
}

test('the core sample draws 8 nodes and 7 edges', async ({ page }) => {
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(async () => (await drawn(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  expect((await drawn(page))?.revision).toBe(1);
  await expect(page.getByTestId('status')).toContainText('8 nodes, 7 edges');
});

test('a file chosen in the picker opens', async ({ page }) => {
  await page.goto('/');
  // The Welcome screen says how to start; the status line says nothing (R11).
  await expect(page.getByTestId('welcome')).toBeVisible();
  await expect(page.getByTestId('status')).toHaveText('');
  await page.getByTestId('open-file').setInputFiles('../testdata/sacm/safety-case-sanitized-strict.sacm.xmi');
  // 133 Claims, 29 ArgumentReasonings and 109 ArtifactReferences. Fitted at the
  // smallest zoom it is still wider than the canvas, so fewer are drawn.
  await expect(page.getByTestId('status')).toContainText('271 nodes');
  await expect.poll(async () => (await drawn(page))?.drawn.nodes).toBeGreaterThan(0);
});

test('a refused file shows its code and place, and no diagram', async ({ page }) => {
  // Something is open and drawn first, so the refusal must clear it.
  await page.goto('/?sample=sacm_example_core_argument.sacm.xmi');
  await expect.poll(async () => (await drawn(page))?.drawn).toEqual({ nodes: 8, edges: 7 });
  await page.getByTestId('open-file').setInputFiles({
    name: 'broken.sacm.xmi',
    mimeType: 'application/xml',
    buffer: Buffer.from('<?xml version="1.0"?>\n<sacm:AssuranceCasePackage\n  oops'),
  });
  await expect(page.getByTestId('status')).toContainText(/Not opened: The file is not well-formed XML\. \[SACM-XML-001 line \d+, column \d+\]/);
  await expect.poll(async () => (await drawn(page))?.drawn).toEqual({ nodes: 0, edges: 0 });
});
