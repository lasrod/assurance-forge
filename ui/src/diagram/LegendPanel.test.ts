import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

import type { Diagram, Legend, LegendEntry, LegendGroup, LegendSymbol } from '../core/Core';
import { MESSAGES } from '../i18n/messages';
import { GROUP_WORDS, legendGroups, SYMBOL_WORDS } from './LegendPanel';
import { legendWords, wordsFor } from '../viewer/words';

// The codes the core sends, as the contract's TypeScript declares them.
const bindings = readFileSync(new URL('../../../crates/af-api/bindings/api.ts', import.meta.url), 'utf8');
function union(name: string): string[] {
  const line = bindings.split('\n').find((each) => each.startsWith(`export type ${name} = `)) ?? '';
  return [...line.matchAll(/"([^"]+)"/g)].map((match) => match[1]);
}

describe('the Legend’s words (#1320)', () => {
  it('names every symbol the core sends, and says its meaning, in English and in Japanese', () => {
    const symbols = union('LegendSymbol');
    expect(symbols.length).toBe(34);
    expect(Object.keys(SYMBOL_WORDS).sort()).toEqual([...symbols].sort());
    for (const symbol of symbols) {
      const keys = SYMBOL_WORDS[symbol as LegendSymbol];
      for (const key of keys ?? []) {
        expect(MESSAGES.en[key], `${symbol}: ${key}`).toMatch(/\S/);
        expect(MESSAGES.ja[key], `${symbol}: ${key}`).toMatch(/\S/);
      }
      expect(keys, symbol).toHaveLength(2);
    }
  });

  it('names every group the core sends in both languages', () => {
    const groups = union('LegendGroup');
    expect(Object.keys(GROUP_WORDS).sort()).toEqual([...groups].sort());
    for (const group of groups) {
      const key = GROUP_WORDS[group as LegendGroup];
      expect(MESSAGES.en[key], group).toMatch(/\S/);
      expect(MESSAGES.ja[key], group).toMatch(/\S/);
    }
  });
});

describe('the exported viewer’s legend words (#1320)', () => {
  it('are the app’s, for every symbol and group, in English and in Japanese', () => {
    for (const language of ['en', 'ja'] as const) {
      const words = wordsFor(language);
      for (const symbol of union('LegendSymbol') as LegendSymbol[]) {
        for (const group of union('LegendGroup') as LegendGroup[]) {
          const [name, meaning] = SYMBOL_WORDS[symbol];
          expect(legendWords(words, symbol, group), `${language} ${symbol} ${group}`).toEqual({
            name: MESSAGES[language][name],
            meaning: MESSAGES[language][meaning],
            group: MESSAGES[language][GROUP_WORDS[group]],
          });
        }
      }
      expect(words.legend).toBe(MESSAGES[language].legend);
    }
    expect(legendWords(wordsFor('en'), 'noSuchSymbol', 'elements')).toBeNull();
  });
});

describe('legendGroups, what the Legend lists', () => {
  const diagram: Diagram = { nodes: [], edges: [], bounds: { x: 0, y: 0, width: 10, height: 10 } };
  const entry = (symbol: LegendSymbol, group: LegendGroup): LegendEntry => ({ symbol, group, diagram });
  const legend: Legend = {
    entries: [
      entry('goal', 'elements'),
      entry('strategy', 'elements'),
      entry('supportedBy', 'relationships'),
      entry('undeveloped', 'decorators'),
      entry('challenge', 'confidence'),
    ],
    used: ['goal', 'challenge'],
  };
  const listed = (shown: 'case' | 'all') => legendGroups(legend, shown).map(({ group, entries }) => [group, entries.map((each) => each.symbol)]);

  it('lists every symbol under its group, in the legend’s order, for All', () => {
    expect(listed('all')).toEqual([
      ['elements', ['goal', 'strategy']],
      ['relationships', ['supportedBy']],
      ['decorators', ['undeveloped']],
      ['confidence', ['challenge']],
    ]);
  });

  it('lists only what the diagram shown draws for In this case, and no group left empty', () => {
    expect(listed('case')).toEqual([
      ['elements', ['goal']],
      ['confidence', ['challenge']],
    ]);
    expect(legendGroups({ ...legend, used: [] }, 'case')).toEqual([]);
  });
});
