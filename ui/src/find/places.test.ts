import { describe, expect, it } from 'vitest';

import { keepPlace, takePlace } from './places';

const same = (a: string, b: string) => a === b;

describe('the places Back returns to', () => {
  it('keeps where the user was, and not where Find led', () => {
    const first = keepPlace([], 'A', null, same);
    expect(first).toEqual(['A']);
    // From the result opened to the next: no place of the user's.
    expect(keepPlace(first, 'result', 'result', same)).toEqual(['A']);
    // Moved on by hand: one.
    expect(keepPlace(first, 'parent', 'result', same)).toEqual(['A', 'parent']);
  });

  it('keeps the last twenty', () => {
    const all = Array.from({ length: 25 }, (_, at) => `${at}`).reduce<string[]>((kept, place) => keepPlace(kept, place, null, same), []);
    expect(all).toHaveLength(20);
    expect(all[0]).toBe('5');
  });

  it('passes over a place that is gone, and has none when all are', () => {
    expect(takePlace(['A', 'B', 'gone'], (place) => place !== 'gone')).toEqual({ place: 'B', left: ['A'] });
    expect(takePlace(['gone'], (place) => place !== 'gone')).toBeNull();
    expect(takePlace([], () => true)).toBeNull();
  });
});
