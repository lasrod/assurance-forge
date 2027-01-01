// @vitest-environment happy-dom
//
// The keys Back and Forward are heard by on the desktop (#2020); the moves
// themselves are in e2e/diagram-history.spec.ts.

import { describe, expect, it } from 'vitest';
import { historyKey } from './useDiagramHistory';

const key = (key: string, held: KeyboardEventInit = {}) => new KeyboardEvent('keydown', { key, ...held });

describe('historyKey', () => {
  it('is Alt with an arrow, and no other key held', () => {
    expect(historyKey(key('ArrowLeft', { altKey: true }), false)).toBe(-1);
    expect(historyKey(key('ArrowRight', { altKey: true }), false)).toBe(1);
    expect(historyKey(key('ArrowLeft'), false)).toBeNull();
    expect(historyKey(key('ArrowLeft', { altKey: true, shiftKey: true }), false)).toBeNull();
    expect(historyKey(key('ArrowLeft', { altKey: true, ctrlKey: true }), false)).toBeNull();
    expect(historyKey(key('[', { metaKey: true }), false)).toBeNull();
  });

  it('is ⌘ with a bracket on macOS, where ⌥ and an arrow move by a word', () => {
    expect(historyKey(key('[', { metaKey: true }), true)).toBe(-1);
    expect(historyKey(key(']', { metaKey: true }), true)).toBe(1);
    // As typed on a Swedish or a German keyboard.
    expect(historyKey(key('[', { metaKey: true, altKey: true }), true)).toBe(-1);
    expect(historyKey(key('ArrowLeft', { altKey: true }), true)).toBeNull();
  });
});
