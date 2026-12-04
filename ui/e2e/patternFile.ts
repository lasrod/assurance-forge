// A sample opened as a pattern file (R24, W64): its root package made
// abstract. The pattern editor's commands are offered only there (W65), so
// the specs that set pattern notation open their samples this way.

import { readFileSync } from 'node:fs';
import { expect, type Page } from '@playwright/test';

/** `text` with its root `AssuranceCasePackage` abstract. */
export function asPattern(text: string): string {
  const root = '<sacm:AssuranceCasePackage ';
  if (!text.includes(root)) throw new Error('setup: no root case package');
  return text.replace(root, `${root}isAbstract="true" `);
}

/** testdata/sacm's `sample` opened as a pattern, with the page's `query` (`&lang=ja`). */
export async function openAsPattern(page: Page, sample: string, query = '') {
  const text = asPattern(readFileSync(`../testdata/sacm/${sample}`, 'utf8'));
  await page.goto(query ? `/?${query.replace(/^&/, '')}` : '/');
  await page.getByTestId('open-file').setInputFiles({ name: sample, mimeType: 'application/xml', buffer: Buffer.from(text) });
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge))?.revision ?? null).toBe(1);
  await expect.poll(async () => (await page.evaluate(() => window.__assuranceForge!)).viewport?.scale ?? null).not.toBeNull();
}
