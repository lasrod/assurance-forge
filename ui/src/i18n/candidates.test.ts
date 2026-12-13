// A pre-check's candidate in Element Properties, and the finding filed from
// it, say neither the node selected nor the guideline under the words (#1119);
// the Problems panel's words still name both.

import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Problem } from '../core/Core';
import { wordCandidate } from './candidates';
import { wordProblem } from './problems';

const sn2 = [{ id: 'id-Sn2', identifier: 'Sn2', kind: 'solution' as const }];

const candidate = (code: string, more: Partial<Problem> = {}): Problem => ({
  source: 'guidelines',
  severity: 'info',
  code,
  requirement: 'EV.4',
  template: null,
  arguments: [],
  elements: sn2,
  relationship: null,
  line: null,
  column: null,
  repairs: [],
  ...more,
});

/** Every pre-check code the Problems panel words, from its English words. */
const PRECHECKS = [...new Set([...readFileSync(new URL('./problems.ts', import.meta.url), 'utf8').matchAll(/^ {2}'(check-[a-z-]+)':/gm)].map((match) => match[1]))]
  .filter((code) => !code.endsWith('-branch'));

describe('a pre-check candidate in words beside its node (#1119)', () => {
  it('says what is wrong, without the node or the guideline, where the Problems panel says both', () => {
    const whole = candidate('check-evidence-citation-precision');
    expect(wordCandidate(whole, 'en')).toBe(
      'Cites a whole artifact with no section, table, figure, test identifier or fragment, or source, test or data file path.',
    );
    expect(wordProblem(whole, 'en')).toMatch(/^Solution Sn2 cites a whole artifact.*: a candidate for EV\.4\.$/);
    expect(wordCandidate(whole, 'ja')).toBe('節・表・図・試験 ID・フラグメントも、ソース・試験・データファイルのパスも示さずに成果物全体を引用しています。');
  });

  it('has such words, one sentence in each language, for every pre-check the Problems panel words', () => {
    expect(PRECHECKS.length).toBeGreaterThanOrEqual(5);
    for (const code of PRECHECKS) {
      for (const language of ['en', 'ja'] as const) {
        const words = wordCandidate(candidate(code, { requirement: 'EV.1' }), language);
        expect(words, `${code} ${language}`).not.toBe(wordProblem(candidate(code, { requirement: 'EV.1' }), language));
        expect(words, `${code} ${language}`).not.toMatch(/Sn2|ソリューション|candidate|候補|[A-Z]{2}\.\d/);
        expect(words.match(/[.。]/g), `${code} ${language}`).toHaveLength(1);
        expect(words, `${code} ${language}`).toMatch(/[.。]$/);
      }
    }
  });

  it('says what the Problems panel says of it, without its subject, so one fact reads one way on both', () => {
    for (const code of [...PRECHECKS, 'check-evidence-state-fixed-branch']) {
      const shown = code.endsWith('-branch')
        ? candidate('check-evidence-state-fixed', { arguments: [{ name: 'branch', value: { type: 'text', value: 'main' } }] })
        : candidate(code);
      for (const language of ['en', 'ja'] as const) {
        const predicate = wordCandidate(shown, language).replace(/[.。]$/, '');
        const said = wordProblem(shown, language);
        expect(language === 'en' ? said.toLowerCase() : said, `${code} ${language}`).toContain(language === 'en' ? predicate.toLowerCase() : predicate);
      }
    }
  });

  it('names the branch an EV.8 location is on, as the Problems panel does (#998)', () => {
    const onBranch = candidate('check-evidence-state-fixed', {
      requirement: 'EV.8',
      arguments: [
        { name: 'branch', value: { type: 'text', value: 'main' } },
        { name: 'location', value: { type: 'text', value: 'https://github.com/o/r/blob/main/x.rs' } },
      ],
    });
    expect(wordCandidate(onBranch, 'en')).toBe('Cites a location on the branch “main”, which moves.');
    expect(wordCandidate(onBranch, 'ja')).toBe('ブランチ「main」上の場所を引用しており、その内容は固定されていません。');
    expect(wordCandidate(candidate('check-evidence-state-fixed', { requirement: 'EV.8' }), 'en')).toBe('Cites content that may change, with no fixed version.');
    // A branch's name as it is, a `$` in it too.
    const odd = candidate('check-evidence-state-fixed', { requirement: 'EV.8', arguments: [{ name: 'branch', value: { type: 'text', value: 'fix$&x$$' } }] });
    expect(wordCandidate(odd, 'en')).toBe('Cites a location on the branch “fix$&x$$”, which moves.');
  });

  it('words a code it has no words for as the Problems panel does', () => {
    const other = candidate('AF-REG-002');
    expect(wordCandidate(other, 'en')).toBe(wordProblem(other, 'en'));
  });
});
