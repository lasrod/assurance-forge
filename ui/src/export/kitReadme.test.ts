import { describe, expect, it } from 'vitest';

import { kitReadme } from './kitReadme';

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
});
