import { describe, expect, it } from 'vitest';
import { undoable } from './statusUndo';

describe('the status line’s Undo (UT3)', () => {
  const replaced = { kind: 'undevelopedSet', undeveloped: true, identifier: 'G3', wasContract: true, revision: 4 } as const;

  it('is offered for a mark that replaced another, while that edit is the last', () => {
    expect(undoable(replaced, { revision: 4, canUndo: true })).toBe(4);
    // Another edit came after it, or the history has not come yet.
    expect(undoable(replaced, { revision: 5, canUndo: true })).toBeNull();
    expect(undoable(replaced, null)).toBeNull();
    expect(undoable(replaced, { revision: 4, canUndo: false })).toBeNull();
  });

  it('is not offered where the edit changed only what was clicked', () => {
    expect(undoable({ ...replaced, wasContract: false }, { revision: 4, canUndo: true })).toBeNull();
    expect(undoable({ kind: 'undone' }, { revision: 4, canUndo: true })).toBeNull();
    expect(undoable({ ...replaced, revision: undefined }, { revision: 4, canUndo: true })).toBeNull();
  });
});
