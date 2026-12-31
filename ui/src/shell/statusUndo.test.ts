import { describe, expect, it } from 'vitest';
import { besideEdit, undoable } from './statusUndo';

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

describe('news beside the last edit (#1075)', () => {
  const edit = { kind: 'textChanged', field: 'statement', made: 4 } as const;
  const filed = { kind: 'agentFiled', client: 'Claude Code', what: 'finding', id: 'F1', node: 'G3' } as const;
  const saved = { kind: 'agentSaved', client: 'Claude Code', case: 'brake.sacm', review: null } as const;

  it('keeps the edit, and so its Undo, beside an agent’s news', () => {
    const said = besideEdit(edit, filed);
    expect(said).toEqual({ ...filed, made: 4, edit });
    expect(undoable(said, { revision: 4, canUndo: true })).toBe(4);
  });

  it('keeps the same edit through news after news', () => {
    const said = besideEdit(besideEdit(edit, filed), saved);
    expect(said).toEqual({ ...saved, made: 4, edit });
  });

  it('leaves why an accept was refused, where it is of the change that refused it (#1929)', () => {
    const refused = { kind: 'notAccepted', ids: ['P1'], changed: 'F1' } as const;
    expect(besideEdit(refused, filed)).toBe(refused);
    const other = { ...filed, id: 'F2' };
    expect(besideEdit(refused, other)).toBe(other);
  });

  it('is the news alone after a message of no edit', () => {
    expect(besideEdit({ kind: 'saved', name: 'brake.sacm', downloaded: false }, filed)).toBe(filed);
    expect(besideEdit({ kind: 'undone' }, saved)).toBe(saved);
  });
});
