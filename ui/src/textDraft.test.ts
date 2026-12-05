import { describe, expect, it } from 'vitest';
import { afterAnswer, followAnswer, followValue, toSend } from './textDraft';

describe('toSend', () => {
  it('sends nothing for a draft the user has not changed, though a single line would trim it', () => {
    expect(toSend('Safe ', 'Safe ', null, false)).toBeNull();
    expect(toSend('  ', '  ', null, false)).toBeNull();
    expect(toSend('Safe', 'Safe', null, true)).toBeNull();
  });

  it('sends a single line without the space around it, and prose as typed', () => {
    expect(toSend(' G1 ', 'G0', null, false)).toBe('G1');
    expect(toSend('Safe ', 'Safe', null, false)).toBeNull();
    expect(toSend('Two\nlines ', 'One', null, true)).toBe('Two\nlines ');
  });

  it('does not send again a text that is on its way', () => {
    expect(toSend('Braking', 'Old', 'Braking', false)).toBeNull();
    expect(toSend('Braking is safe', 'Old', 'Braking', false)).toBe('Braking is safe');
  });
});

describe('followValue', () => {
  it('follows the element when the draft is what it started from, or what was sent', () => {
    expect(followValue('Old', 'Old', null, 'Undone')).toBe('Undone');
    expect(followValue('Braking', 'Old', 'Braking', 'Braking')).toBe('Braking');
  });

  it('keeps what was typed after the text was sent', () => {
    expect(followValue('Braking is safe', 'Old', 'Braking', 'Braking')).toBe('Braking is safe');
  });
});

describe('afterAnswer', () => {
  it('keeps the draft when the text was applied, or was that already', () => {
    expect(afterAnswer('G1', 'G1', 'applied', 'G1', false)).toBe('G1');
    expect(afterAnswer('G1', 'G1', 'unchanged', 'G0', false)).toBe('G1');
  });

  it('puts back a refused single line, unless the user has typed since', () => {
    expect(afterAnswer('', '', 'refused', 'G1', false)).toBe('G1');
    expect(afterAnswer('G2', 'G', 'refused', 'G1', false)).toBe('G2');
  });

  it('keeps refused prose, which would otherwise be lost', () => {
    expect(afterAnswer('Three paragraphs', 'Three paragraphs', 'refused', 'Old', true)).toBe('Three paragraphs');
  });
});

describe('followAnswer', () => {
  it('follows a newer answer with the same text when the text applied in between was never shown', () => {
    // Set to "B", then taken back before an answer holding "B" was read.
    expect(followAnswer('B', 'A', null, 'A', 'B')).toBe('A');
    expect(followAnswer('A', 'A', null, 'A', null)).toBe('A');
  });

  it('keeps what was typed since, and a text on its way, for its own answer', () => {
    expect(followAnswer('C', 'A', null, 'A', 'B')).toBe('C');
    // An older answer comes while "B" is on its way: the draft stays "B".
    expect(followAnswer('B', 'A', 'B', 'A', null)).toBe('B');
  });
});

describe('followValue after a text applied', () => {
  it('follows another text when the draft is the one applied, whose answer was never shown', () => {
    expect(followValue('B', 'A', null, 'C', 'B')).toBe('C');
    expect(followValue('D', 'A', null, 'C', 'B')).toBe('D');
  });
});
