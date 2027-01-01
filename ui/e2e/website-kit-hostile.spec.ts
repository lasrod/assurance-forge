// A website kit runs no script from a case's text in its reader's browser
// (EX1 of docs/security/threat-model.md). Every text of the case, its file's
// name and the review's findings is markup that would run a script wherever it
// was read as markup. The kit is served with no content security policy, which
// would hide such a fault, and used as a reader uses it: each node chosen, its
// terms, its evidence, the glossary, the legend, a link to a node. Then its
// picture is opened by itself.

import { expect, test, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { extname } from 'node:path';

const run = (word: string) => `ran('${word}')`;
/** Markup around `word`, by what it ends: an attribute, an element of the page or of the picture, a comment, a script. */
const HOSTILE = [
  (word: string) => `"><x-hostile></x-hostile><img src=x onerror="${run(word)}">${word}`,
  (word: string) => `'><svg onload="${run(word)}"><x-hostile></x-hostile></svg>${word}`,
  (word: string) => `${word}" onmouseover="${run(word)}" onfocus="${run(word)}" onclick="${run(word)}" data-hostile="`,
  // Double quotes in the script, as single ones end the attribute it is in.
  (word: string) => `${word}' onmouseover='ran("${word}")' onclick='ran("${word}")' data-hostile='`,
  (word: string) => `--></script></style></title></text></svg></af-diagram><script>${run(word)}</script><x-hostile></x-hostile>${word}`,
  (word: string) => `]]></tspan><script>${run(word)}</script><a href="javascript:${run(word)}"><x-hostile></x-hostile>${word}</a>`,
  (word: string) => `${word}<!--<script>${run(word)}//`,
  (word: string) => `&lt;img src=x onerror=${run(word)}&gt;&#60;x-hostile&#62;${word}`,
];
const xml = (text: string) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const unxml = (text: string) => text.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');

const NAME = `case"><img src=x onerror="${run('fileName')}">'<x-hostile>`;
const TERM = `<b onclick="${run('term')}">hazard</b>`;

/** A node's id in the file. */
const ID = `G2"><img/src=x/onerror=${run('id')}><x-hostile>`;

/** The sample with a glossary, each of its texts hostile, and those a reader of the kit is shown. */
function hostileCase(shift: number) {
  const texts: string[] = [];
  const shown: string[] = [];
  const hostile = (text: string) => {
    const word = `word${texts.length}`;
    // An address stays one, with no space, which alone would keep it from being a link.
    const address = /^\s*[a-z]{4,}:/i.test(text);
    const made = address ? `${text.replace(/alert\([^)]*\)|msgbox\(1\)/i, run(word))}#"><img/src=x/onerror=${run(word)}><x-hostile>${word}` : HOSTILE[(texts.length + shift) % HOSTILE.length](word);
    texts.push(made);
    return made;
  };
  const terms = `<terminologyPackage xmi:id="tp"><name content="Terms" />
    <terminologyElement xmi:type="sacm:Category" xmi:id="cat"><name content="Scope" /></terminologyElement>
    <terminologyElement xmi:type="sacm:Term" xmi:id="term" value="${xml(TERM)}" category="cat" externalReference="ISO"><name content="Hazard" />
      <description xmi:id="d_term"><content><value lang="en" content="A source of harm." /></content></description></terminologyElement>
  </terminologyPackage>`;
  const sample = readFileSync('../testdata/sacm/export-reading.sacm.xmi', 'utf8').replace('<artifactPackage ', `${terms}<artifactPackage `);
  const made = sample
    .split('\n')
    .map((line) =>
      // What a kind is recorded by is not a text.
      line.includes('taggedValue')
        ? line
        : line.replace(/(<name content=|<value lang="\w+" content=)"([^"]*)"/g, (_, start: string, text: string) => {
            const made = hostile(unxml(text));
            // A kit in English: a node's identifier, each statement, location and definition. Not a package's name or a
            // resource's, a relation's, or a text in Japanese.
            if (start.includes('"en"') || /^(G|S|Sn)\d$/.test(text)) shown.push(made);
            return `${start}"${xml(made)}"`;
          }),
    )
    .join('\n')
    .replace(/(?<=(?:xmi:id|source|target)=")G2(?=[ "])/g, xml(ID))
    // The term is used in the first node's statement.
    .replace(/(xmi:id="d_G1"><content><value lang="en" content=")/, `$1${xml(TERM)} `);
  expect(texts.length).toBeGreaterThan(50);
  return { file: made, shown };
}

/** The review of the sample, each problem and repair hostile, and those a kit shows: of each open finding. */
function hostileReview(shift: number) {
  const report = JSON.parse(readFileSync('e2e/fixtures/export-reading.review.json', 'utf8')) as { findings: { problem: string; repair: string | null; status: { state: string } }[] };
  report.findings.forEach((finding, at) => {
    finding.problem = HOSTILE[(at + shift) % HOSTILE.length](`problem${at}`);
    finding.repair = HOSTILE[(at + shift + 1) % HOSTILE.length](`repair${at}`);
  });
  return { file: JSON.stringify(report), said: report.findings.filter((finding) => finding.status.state === 'open').flatMap((finding) => [finding.problem, finding.repair!]) };
}

/** The files of a stored `.zip`, read by its central directory. */
function unzipped(zip: Buffer): Map<string, Buffer> {
  const end = zip.length - 22;
  let at = zip.readUInt32LE(end + 16);
  const files = new Map<string, Buffer>();
  for (let n = zip.readUInt16LE(end + 10); n > 0; n--) {
    const nameLength = zip.readUInt16LE(at + 28);
    const header = zip.readUInt32LE(at + 42);
    const data = header + 30 + zip.readUInt16LE(header + 26) + zip.readUInt16LE(header + 28);
    files.set(zip.subarray(at + 46, at + 46 + nameLength).toString('utf-8'), zip.subarray(data, data + zip.readUInt32LE(at + 24)));
    at += 46 + nameLength;
  }
  return files;
}

const TYPES: Record<string, string> = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.woff2': 'font/woff2', '.svg': 'image/svg+xml' };

/** `files` served from memory, as a file's name here is not one every system can keep, with no policy. */
async function served(files: Map<string, Buffer | string>) {
  const server = createServer((request, response) => {
    const name = decodeURIComponent(new URL(request.url ?? '/', 'http://localhost').pathname.slice(1));
    const bytes = files.get(name);
    response.statusCode = bytes === undefined ? 404 : 200;
    response.setHeader('Content-Type', TYPES[extname(name)] ?? 'text/plain');
    response.end(bytes ?? '');
  });
  await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
  return {
    origin: `http://127.0.0.1:${(server.address() as AddressInfo).port}`,
    close: () =>
      new Promise<void>((resolve) => {
        server.close(() => resolve());
        server.closeAllConnections();
      }),
  };
}

/** What the page has that no kit of a harmless case has, its shadow roots looked into: nothing, when each text is text. */
const foreign = (page: Page) =>
  page.evaluate(() => {
    const found: string[] = [];
    const walk = (root: Document | ShadowRoot) => {
      for (const element of root.querySelectorAll('*')) {
        const name = element.localName;
        if (['x-hostile', 'img', 'iframe', 'object', 'embed', 'b'].includes(name)) found.push(name);
        if (name === 'script' && !/\/af-diagram-1\.js$/.test((element as HTMLScriptElement).src)) found.push(`script ${element.textContent}`);
        for (const attribute of element.attributes) {
          if (attribute.name.startsWith('on') || attribute.name === 'data-hostile') found.push(`${name} ${attribute.name}`);
          // The kit's own links are to its pages, a web address or a mail address.
          if (/^(xlink:)?href$/.test(attribute.name) && !/^(https?:|mailto:|#)/i.test(attribute.value)) found.push(`${name} ${attribute.value}`);
        }
        if (element.shadowRoot) walk(element.shadowRoot);
      }
    };
    walk(document);
    return found;
  });

/**
 * Hears each script that runs in `page`, and each message a script shows: kept
 * here, not in the page, whose own record goes with each document it leaves.
 */
async function heard(page: Page) {
  const ran: string[] = [];
  const dialogs: string[] = [];
  page.on('dialog', (dialog) => {
    dialogs.push(dialog.message());
    void dialog.dismiss();
  });
  await page.exposeFunction('ran', (word: string) => void ran.push(word));
  return { ran, dialogs };
}

/** Puts `text` in the page as markup, as a page that did not escape it would. */
const asMarkup = (page: Page, text: string) =>
  page.evaluate((markup) => {
    const host = document.createElement('div');
    host.innerHTML = markup;
    document.body.append(host);
  }, text);

// Each text is another kind of markup in each: the first texts are the names, which a page shows in the most places.
// Each is opened in the two ways a reader opens a kit.
for (const shift of HOSTILE.keys()) {
  test.describe(`with markup of kind ${shift + 1} first`, () => {
    test('a kit of a case whose texts are markup shows them as text and runs none of them', async ({ page, context }, info) => {
      test.slow();
      const { file, shown } = hostileCase(shift);
      const review = hostileReview(shift);
      await page.setViewportSize({ width: 1280, height: 900 });
      await page.goto('/');
      await page.getByTestId('open-file').setInputFiles({ name: `${NAME}.sacm.xmi`, mimeType: 'application/xml', buffer: Buffer.from(file) });
      await expect.poll(() => page.evaluate(() => window.__assuranceForge?.revision)).toBe(1);
      await page.getByTestId('open-review-file').setInputFiles({ name: 'case.review.json', mimeType: 'application/json', buffer: Buffer.from(review.file) });
      await expect(page.getByRole('tab', { name: /^Review \(\d+\)$/ }).or(page.locator('.datum-rail').getByRole('button', { name: /^Review \(\d+\)$/ })).filter({ visible: true }).first()).toBeVisible();
      await page.getByRole('menuitem', { name: 'File', exact: true }).click();
      await page.getByRole('menu', { name: 'File' }).getByRole('menuitem', { name: 'Export', exact: true }).click();
      await page.getByRole('menuitem', { name: 'Diagram for a Website…' }).click();
      // All that a reader can be given of the case.
      for (const box of await page.getByTestId('export-page-readers').getByRole('checkbox').all()) if (await box.isEnabled()) await box.check();
      const download = page.waitForEvent('download');
      await page.getByTestId('export-page-export').click();
      const path = info.outputPath('kit.zip');
      await (await download).saveAs(path);
      const kit = new Map<string, Buffer | string>(unzipped(readFileSync(path)));

      const names = [...kit.keys()];
      const data = names.find((name) => name.endsWith('.diagram.json'))!;
      const picture = names.find((name) => name.endsWith('.svg'))!;
      // The file's name is in the kit's own names, but for what no file's name can have on every system.
      expect(data).toBe("case img src=x onerror= ran('fileName') ' x-hostile.diagram.json");
      // The policy index.html has of its own would hide a fault: taken out here.
      const index = kit.get('index.html')!.toString('utf-8');
      const bare = index.replace(/<meta http-equiv="Content-Security-Policy"[^>]*>/, '');
      expect(bare).not.toBe(index);
      kit.set('bare.html', bare);
      // The element on a page of a site that has no policy.
      kit.set('page.html', `<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>A page</title><script type="module" src="af-diagram-1.js"></script></head><body><af-diagram id="case" src="${encodeURIComponent(data)}"></af-diagram></body></html>`);
      const server = await served(kit);
      try {
        for (const name of ['bare.html', 'page.html']) {
          const reader = await context.newPage();
          const { ran, dialogs } = await heard(reader);
          await reader.setViewportSize({ width: 1280, height: 1000 });
          await reader.goto(`${server.origin}/${name}`);
          await expect(reader.locator('af-diagram [role=tree]')).toBeAttached();
          // A script run in the page is heard here, and still known once the
          // page has gone on to others: shown with the first kind of markup.
          await asMarkup(reader, HOSTILE[0]('before'));
          await expect.poll(() => ran).toEqual(['before']);
          await reader.reload();
          await expect(reader.locator('af-diagram [role=tree]')).toBeAttached();
          const said = new Set<string>();
          // What is shown now, and nothing of it markup: a pane shows one thing at a time.
          const see = async () => {
            said.add(await reader.locator('af-diagram').evaluate((host) => `${document.title}\n${host.shadowRoot!.textContent}`));
            expect(await foreign(reader)).toEqual([]);
          };
          await see();
          const glossary = reader.locator('.afv-glossary-toggle');
          const legend = reader.locator('.afv-legend-toggle');
          for (const toggle of [glossary, legend]) {
            if ((await toggle.getAttribute('aria-pressed')) !== 'true') await toggle.click();
            await see();
          }
          // The term in the drawing, under the pointer: its definition shows.
          await reader.locator('.afv-hit-term').first().hover();
          await expect(reader.locator('.afv-tip')).toBeVisible();
          await see();
          await reader.keyboard.press('Escape');
          const rows = reader.locator('af-diagram [role=treeitem]');
          const count = await rows.count();
          expect(count).toBeGreaterThan(8);
          const links = new Set<string>();
          for (let at = 0; at < count; at++) {
            await rows.nth(at).click();
            links.add(reader.url());
            await expect(reader.locator('.afv-details')).toBeVisible();
            for (const term of await reader.locator('.afv-details .afv-term').all()) {
              await term.click();
              await expect(term).toHaveAttribute('aria-expanded', 'true');
              await see();
              await term.press('Escape');
            }
            for (const location of await reader.locator('.afv-details .afv-location').all()) {
              await location.hover();
              // A web or mail address alone is a link, which is pointed at and
              // not opened; the others are clicked, and do nothing.
              const link = (await location.evaluate((each) => each.localName)) === 'a';
              links.add(link ? 'a location linked' : 'a location not linked');
              if (!link) await location.click();
            }
            await see();
          }
          await reader.locator('.afv-details .afv-close').click();
          // The link to the node whose id is markup, opened.
          expect([...links]).toEqual(expect.arrayContaining(['a location linked', 'a location not linked']));
          const link = [...links].find((each) => each.startsWith('http') && decodeURIComponent(new URL(each).hash).includes(ID));
          expect(link).toBeDefined();
          await reader.goto('about:blank');
          await reader.goto(link!);
          await expect(reader.locator('.afv-details')).toBeVisible();
          await see();

          // What the page called last has been told once it answers this.
          await reader.evaluate(() => (window as unknown as { ran: (word: string) => Promise<void> }).ran('after'));
          expect(ran).toEqual(['before', 'after']);
          expect(dialogs).toEqual([]);
          // The texts were there to run: each is shown, as it is written.
          const words = [...said].join('\n');
          expect(shown.filter((text) => !words.includes(text))).toEqual([]);
          expect(words).toContain(TERM);
          expect(review.said.filter((text) => !words.includes(text))).toEqual([]);
          await reader.screenshot({ path: info.outputPath(`${name}.png`) });

          // And is heard still: the first kind of markup, read as markup, runs.
          await asMarkup(reader, HOSTILE[0]('control'));
          await expect.poll(() => ran).toEqual(['before', 'after', 'control']);
          expect(await foreign(reader)).toEqual(['x-hostile', 'img', 'img onerror']);
          await reader.close();
        }

        // The picture, opened by itself, where a script in it would run.
        const reader = await context.newPage();
        const { ran, dialogs } = await heard(reader);
        await reader.goto(`${server.origin}/${encodeURIComponent(picture)}`);
        expect(await reader.evaluate(() => document.documentElement.localName)).toBe('svg');
        expect(await reader.evaluate(() => document.documentElement.textContent)).toContain('word');
        expect(await foreign(reader)).toEqual([]);
        await reader.evaluate(() => (window as unknown as { ran: (word: string) => Promise<void> }).ran('after'));
        expect(ran).toEqual(['after']);
        expect(dialogs).toEqual([]);
        await reader.close();
      } finally {
        await server.close();
      }
    });
  });
}
