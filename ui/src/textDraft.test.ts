import { describe, expect, it } from 'vitest';
import { afterAnswer, followAnswer, followValue, standing, toSend } from './textDraft';

describe('toSend', () => {
  it('sends nothing for a draft the user has not changed, though a single line would trim it', () => {
    expect(toSend('Safe ', 'Safe ', false)).toBeNull();
    expect(toSend('  ', '  ', false)).toBeNull();
    expect(toSend('Safe', 'Safe', true)).toBeNull();
  });

  it('sends a single line without the space around it, and prose as typed', () => {
    expect(toSend(' G1 ', 'G0', false)).toBe('G1');
    expect(toSend('Safe ', 'Safe', false)).toBeNull();
    expect(toSend('Two\nlines ', 'One', true)).toBe('Two\nlines ');
  });

  it('does not send again a text that is on its way', () => {
    expect(toSend('Braking', standing('Braking', null, 'Old'), false)).toBeNull();
    expect(toSend('Braking is safe', standing('Braking', null, 'Old'), false)).toBe('Braking is safe');
  });

  it('sends a text applied before the one on its way, written again: the last written wins', () => {
    // B applied while the answers still show A, then C sent: B again is a change.
    expect(toSend('B', standing('C', 'B', 'A'), false)).toBe('B');
    expect(toSend('C', standing('C', 'B', 'A'), false)).toBeNull();
  });

  it('sends the text shown, typed back over one applied that no answer shows yet, and not the one applied', () => {
    expect(toSend('A', standing(null, 'B', 'A'), false)).toBe('A');
    expect(toSend('B', standing(null, 'B', 'A'), false)).toBeNull();
  });
});

describe('standing', () => {
  it('is the text on its way, else the one applied, else the one shown', () => {
    expect(standing('C', 'B', 'A')).toBe('C');
    expect(standing(null, 'B', 'A')).toBe('B');
    expect(standing(null, null, 'A')).toBe('A');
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

describe('afterAnswer after a text applied', () => {
  it('shows the text applied, not the older one an answer still shows, when a single line is refused', () => {
    // B applied while the answers show A; then D refused.
    expect(afterAnswer('D', 'D', 'refused', standing(null, 'B', 'A'), false)).toBe('B');
  });
});
