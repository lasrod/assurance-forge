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

describe('the status line’s Undo for the other marks (UT7, UT8)', () => {
  it('is offered for a contract mark that replaced the undeveloped one', () => {
    const contract = { kind: 'contractSet', supportedByContract: true, identifier: 'G3', wasUndeveloped: true, revision: 7 } as const;
    expect(undoable(contract, { revision: 7, canUndo: true })).toBe(7);
    expect(undoable({ ...contract, wasUndeveloped: false }, { revision: 7, canUndo: true })).toBeNull();
    expect(undoable(contract, { revision: 8, canUndo: true })).toBeNull();
  });

  it('is offered for a public mark that narrowed its module or shared it again, and not for one that changed only the element', () => {
    const narrowed = { kind: 'publicSet', isPublic: true, identifier: 'SG1', module: 'Steering', revision: 2 } as const;
    expect(undoable(narrowed, { revision: 2, canUndo: true })).toBe(2);
    expect(undoable({ ...narrowed, isPublic: false }, { revision: 2, canUndo: true })).toBe(2);
    expect(undoable({ ...narrowed, module: undefined }, { revision: 2, canUndo: true })).toBeNull();
    expect(undoable({ ...narrowed, revision: undefined }, { revision: 2, canUndo: true })).toBeNull();
  });
});
