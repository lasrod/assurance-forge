import { describe, expect, it } from 'vitest';
import { undoable } from './statusUndo';

describe('the status line’s Undo (UT3)', () => {
  const marked = { kind: 'undevelopedSet', undeveloped: true, identifier: 'G3', made: 4 } as const;

  it('is offered for the edit the message says, while that edit is the last', () => {
    expect(undoable(marked, { revision: 4, canUndo: true })).toBe(4);
    expect(undoable({ kind: 'added', added: 'goal', identifier: 'G4', made: 7 }, { revision: 7, canUndo: true })).toBe(7);
    expect(undoable({ kind: 'textChanged', field: 'name', made: 2 }, { revision: 2, canUndo: true })).toBe(2);
  });

  it('is not offered once another edit came after it, or before the history comes', () => {
    expect(undoable(marked, { revision: 5, canUndo: true })).toBeNull();
    expect(undoable(marked, null)).toBeNull();
    expect(undoable(marked, { revision: 4, canUndo: false })).toBeNull();
  });

  it('is not offered beside a message of no edit', () => {
    expect(undoable({ kind: 'undone' }, { revision: 4, canUndo: true })).toBeNull();
    expect(undoable({ kind: 'saved', name: 'brake.sacm', downloaded: false }, { revision: 4, canUndo: true })).toBeNull();
    expect(undoable({ kind: 'editRefused', code: 'AF-EDIT-009', about: null }, { revision: 4, canUndo: true })).toBeNull();
    expect(undoable({ ...marked, made: undefined }, { revision: 4, canUndo: true })).toBeNull();
  });
});
