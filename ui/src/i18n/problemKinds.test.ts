// Every kind of problem has its words (PF3, #1329): each code the core can
// list, as af_agent::meanings lists them for an agent, and each the panel
// words, in English and in Japanese; a pre-check is called what SCCG's
// catalogue calls it, with its guideline.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { PROBLEM_KINDS, problemKind } from './problemKinds';
import { PROBLEM_WORDS } from './problems';

/** A problem's code in af_agent::meanings: GSN's, the registers', the glossary's, the view's, a review finding, libSACM's, a pre-check. */
const PROBLEM_CODE = /"(AF-(?:GSN|REG|LANG|GLOS|VIEW)-\d+|AF-REVIEW-1\d\d|SACM-[A-Z]+-\d+|check-[a-z-]+)"/g;

const meanings = readFileSync(new URL('../../../crates/af-agent/src/meanings.rs', import.meta.url), 'utf8');
const MEANT = [...new Set([...meanings.matchAll(PROBLEM_CODE)].map((match) => match[1]))];

/** A form of a code's words, not a code: its variants (one element or many, a line, a branch, a linked file). */
const VARIANT = /-(self|many|line|challenge|none|end|id|branch|agent|file)$/;
const WORDED = Object.keys(PROBLEM_WORDS.en).filter((key) => !VARIANT.test(key));

const catalogue: { prechecks: { id: string; display_name: string; related_guideline_ids: string[] }[] } = JSON.parse(
  readFileSync(new URL('../../../external/safety-case-core-guidelines/dist/sccg.full.json', import.meta.url), 'utf8'),
);

describe('the kinds of problem (PF3)', () => {
  it('finds the codes it holds to', () => {
    // Well over a hundred: a pattern that matched nothing would hold nothing.
    expect(MEANT.length).toBeGreaterThan(100);
    expect(MEANT).toContain('SACM-MULT-001');
    expect(MEANT).toContain('check-evidence-trace');
    expect(WORDED).toContain('AF-GSN-037');
  });

  it.each(['en', 'ja'] as const)('words every code the core can list, in %s', (language) => {
    const missing = [...new Set([...MEANT, ...WORDED])].filter((code) => PROBLEM_KINDS[language][code] === undefined);
    expect(missing).toEqual([]);
  });

  it('words the same codes in both languages', () => {
    expect(Object.keys(PROBLEM_KINDS.ja).sort()).toEqual(Object.keys(PROBLEM_KINDS.en).sort());
  });

  it('calls a pre-check what the catalogue calls it, with its guideline', () => {
    expect(catalogue.prechecks.length).toBeGreaterThan(0);
    for (const check of catalogue.prechecks) {
      const words = PROBLEM_KINDS.en[check.id];
      expect(words, check.id).toBe(`${check.display_name} (${check.related_guideline_ids.join(', ')} candidate)`);
      for (const guideline of check.related_guideline_ids) expect(PROBLEM_KINDS.ja[check.id], check.id).toContain(guideline);
    }
  });

  it('keeps each short: a name, not a sentence', () => {
    const long = Object.entries(PROBLEM_KINDS.en).filter(([, words]) => words.split(/\s+/).length > 12 || words.endsWith('.'));
    expect(long).toEqual([]);
  });

  it('calls a code of no words of its own by its code, or a libSACM finding', () => {
    expect(problemKind('SACM-MULT-001', 'en')).toBe('More or fewer of something than SACM 2.3 allows');
    expect(problemKind('SACM-MULT-001', 'ja')).toBe('SACM 2.3 が認める数と異なる要素');
    expect(problemKind('SACM-NEW-999', 'en')).toBe('A finding libSACM reported about the file');
    expect(problemKind('AF-NEW-001', 'ja')).toBe('AF-NEW-001');
  });
});
