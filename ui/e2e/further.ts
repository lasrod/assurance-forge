// A case whose G1 has more descriptions than one: a file's own, as no
// description is added here (#2017).

import { readFileSync } from 'node:fs';

import { expect, type Page } from '@playwright/test';

/** Opens the sample shown, `oasc-ja`, again with `texts` as further descriptions of G1 after its second, each in English alone. */
export async function openWithDescriptions(page: Page, texts: readonly string[]) {
  const file = readFileSync('../testdata/sacm/oasc-ja.sacm.xmi', 'utf8');
  const [element] = /<argumentElement xmi:type="sacm:Claim" xmi:id="G1">[\s\S]*?<\/argumentElement>/.exec(file)!;
  const end = element.lastIndexOf('</description>') + '</description>'.length;
  const added = texts.map((text, at) => `<description xmi:id="G1_more_${at}"><content><value lang="en" content="${text}"/></content></description>`).join('');
  const more = file.replace(element, () => element.slice(0, end) + added + element.slice(end));
  // Served as the sample, so the case is open for the first time: revision 1.
  await page.route('**/samples/*', (route) => route.fulfill({ contentType: 'application/xml', body: more }));
  await page.reload();
  await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision ?? null)).toBe(1);
}
