import { describe, expect, it } from 'vitest';

import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import { kitReadme, SNIPPETS } from './kitReadme';

describe("the website kit's README (X5, DX18 a)", () => {
  it.each(['en', 'ja'] as const)('in %s names every file and attribute and gives each system its snippet, starting at the page', (language) => {
    const readme = kitReadme(language);
    for (const placeholder of ['{title}', '{stem}', '{data}', '{script}', '{version}']) expect(readme).toContain(placeholder);
    for (const attribute of ['src', 'id', 'view', 'show', 'highlight', 'selected', 'outline', 'theme', 'lang']) expect(readme).toMatch(new RegExp(`^  ${attribute} +\\S`, 'm'));
    for (const system of ['MkDocs', 'Docusaurus', 'Sphinx', 'Hugo', 'Antora', 'Jekyll']) expect(readme).toContain(system);
    expect(readme).toContain('layouts/shortcodes/af-diagram.html');
    expect(readme).toContain("script-src 'self'");
    // No snippet's path starts at the site's root, which a site served under a prefix would miss.
    expect(readme).not.toMatch(/src="\/(?!\/)/);
  });

  // The Website kit workflow builds a site with each snippet (ui/kit-sites/sites.mjs, #791); the user guide shows the same code.
  it.each(Object.entries(SNIPPETS))('shows the %s snippet in the user guide as in the README', (_, parts) => {
    const guide = readFileSync(fileURLToPath(new URL('../../../docs/user-guide/website-kit.md', import.meta.url)), 'utf-8').replaceAll('\r\n', '\n');
    for (const { code } of parts) {
      if (!code) continue;
      expect(guide).toContain(code.join('\n').replaceAll('{script}', 'af-diagram-1.js').replaceAll('{data}', 'case.diagram.json'));
    }
  });
});
