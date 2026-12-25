// The asks to read the case in a language (#1690): what the core was told
// is always drawn in the end, by the last ask, and once.

import { expect, it } from 'vitest';
import { languageAsks } from './languageAsks';

/** A core that reads `reads`, and what the page has drawn of it. */
function page() {
  const run = languageAsks();
  const at = { reads: 'en', drawn: ['en'], failed: 0, fails: false, current: true };
  const ask = (tag: string) =>
    run({
      current: () => at.current,
      tell: async () => {
        const changed = at.reads !== tag;
        at.reads = tag;
        return changed;
      },
      draw: async (wanted) => {
        if (at.fails) throw new Error('no faces');
        const read = at.reads;
        await Promise.resolve();
        if (!wanted()) return false;
        at.drawn.push(read);
        return true;
      },
      fail: () => (at.failed += 1),
    });
  return { at, ask };
}

it('draws the language asked for, once, and nothing where the core reads it already', async () => {
  const { at, ask } = page();
  await ask('ja');
  await ask('ja');
  expect(at.drawn).toEqual(['en', 'ja']);
});

it('draws it where the same is asked again before the first is drawn', async () => {
  const { at, ask } = page();
  await Promise.all([ask('ja'), ask('ja')]);
  expect(at.drawn).toEqual(['en', 'ja']);
});

it('draws the last of two', async () => {
  const { at, ask } = page();
  await Promise.all([ask('ja'), ask('en')]);
  expect(at.drawn.at(-1)).toBe('en');
  expect(at.drawn).not.toContain('ja');
});

it('draws it when asked again after a drawing that failed, or that an open elsewhere dropped', async () => {
  const { at, ask } = page();
  at.fails = true;
  await ask('ja');
  expect(at.failed).toBe(1);
  at.fails = false;
  at.current = false;
  await ask('ja');
  expect(at.drawn).toEqual(['en']);
  at.current = true;
  await ask('ja');
  expect(at.drawn).toEqual(['en', 'ja']);
});
