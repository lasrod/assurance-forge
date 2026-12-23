// The web addresses a case's text holds, read by each browser's own URL
// parser (#1086): the desktop's `open_address` opens an address only when
// the page's `href` is, byte for byte, the Rust `url` crate's
// serialization of it (crates/af-desktop/src/address.rs), and the page's
// `href` is DATUM's `externalHref`, the webview's parser: Chromium's in
// WebView2 on Windows, WebKit's on macOS and Linux. Node holds the corpus
// to Rust (ui/src/shared/addresses.test.ts, crates/af-weblink/tests/corpus.rs);
// this spec holds Chromium, Firefox and WebKit to it, so a link the page
// shows as one opens in every desktop. Chromium writes the `|` of a path
// as `%7C` where Rust keeps it: an escape of a character RFC 3986 allows
// nowhere is the same address, as `af_weblink::same_address` takes it,
// written here the same way.

import { expect, test } from '@playwright/test';
import { readFileSync } from 'node:fs';

interface Case {
  text: string;
  candidates: string[];
  hrefs: string[];
}

const corpus: { cases: Case[] } = JSON.parse(readFileSync('../testdata/links/corpus.json', 'utf8'));

/** An address with each character RFC 3986 allows nowhere percent-encoded (af-weblink's `UNWRITTEN`). */
const written = (address: string) => address.replace(/[ "<>\\^`{|}]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0')}`);

test("each browser's parser writes every address of the corpus as Rust does", async ({ page }) => {
  await page.goto('/');
  await expect.poll(() => page.evaluate(() => typeof window.__assuranceForgeAddresses)).toBe('function');
  const read = await page.evaluate(
    (texts) => texts.map((text) => window.__assuranceForgeAddresses!(text).map((found) => found.href)),
    corpus.cases.map((each) => each.text),
  );
  const same = (page: string[], rust: string[]) => page.length === rust.length && page.every((href, index) => written(href) === written(rust[index]));
  const differ = corpus.cases.flatMap((each, index) => (same(read[index], each.hrefs) ? [] : [{ text: each.text, page: read[index], rust: each.hrefs }]));
  expect(differ).toEqual([]);
});
