// @vitest-environment happy-dom
//
// What is done with a proposal in several steps, when another case is opened
// between them (#1775): ids begin at P1 in every case, so a step sent then
// would reach the other case's proposal of the same id.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Core, OpenedFile, Proposing, Review } from '../core/Core';
import { useDocument, type CaseDocument } from '../document/useDocument';
import { useProposals } from './useProposals';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let revision: number;
let proposal: string | null;
/** The next answer of the call named waits for this, given when it is asked. */
let waits: { call: string; until: Promise<void> } | null;
let refuses: boolean;
/** What the core was told, each with the case it held then. */
let told: string[];
let held: string;
/** Answers the open dialog, or the recent file asked for: the file chosen, or null for one cancelled or no longer there. */
let chosen: (file: OpenedFile | null) => void;

const waited = async (call: string) => {
  if (waits?.call !== call) return;
  const { until } = waits;
  waits = null;
  await until;
};
const say = (what: string) => void told.push(`${held}: ${what}`);
const showing = (id: string | null) => {
  revision += 1;
  proposal = id;
  return { result: 'shown', revision, proposal };
};
const done = { result: 'done', revision: 1 };
const core = {
  open: async (_bytes: Uint8Array, name: string) => {
    held = name;
    revision = 1;
    proposal = null;
    return { result: 'opened', revision };
  },
  close: async () => undefined,
  dispose: () => undefined,
  initialFile: async () => null,
  onOpenPhase: () => () => undefined,
  setLanguage: async () => undefined,
  setSharedLeaves: async () => false,
  diagram: async () => {
    const made = { revision, layout: revision, package: null, architecture: false };
    await waited('diagram');
    return made;
  },
  outline: async () => ({ revision, rows: [], descriptions: [] }),
  packages: async () => [],
  problems: async () => ({ revision, reviewRevision: 1 }),
  history: async () => {
    const made = { revision, proposal, canUndo: false, canRedo: false, modified: false, reviewModified: false, reviewRevision: 1, rebasing: 0, readOnly: null, pattern: null };
    await waited('history');
    return made;
  },
  element: async () => {
    await waited('element');
    return { public: false, publicIn: [] };
  },
  review: async () => review,
  openProposal: async (id: string) => {
    say(`open ${id}`);
    return showing(id);
  },
  closeProposal: async () => {
    say('close');
    return showing(null);
  },
  acceptProposal: async (id: string) => {
    say(`accept ${id}`);
    if (refuses) return { result: 'refused', code: 'AF-REVIEW-014' };
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
  },
  rejectProposal: async (id: string) => {
    say(`reject ${id}`);
    await waited('reject');
    return done;
  },
  reopenProposal: async (id: string) => {
    say(`reopen ${id}`);
    return done;
  },
  acceptPatternProposal: async (id: string) => {
    say(`accept pattern ${id}`);
    await waited('pattern');
    return done;
  },
  openProposedPattern: async (_name: string, id: string) => {
    say(`open pattern ${id}`);
    return { result: 'opened', revision };
  },
  setProposalWhy: async (id: string) => {
    say(`why ${id}`);
    return done;
  },
  remakeProposal: async (id: string) => {
    say(`remake ${id}`);
    return done;
  },
  openDialog: () => new Promise<OpenedFile | null>((resolve) => (chosen = resolve)),
  undo: async () => {
    say('undo');
    return { result: 'refused', code: 'AF-EDIT-008' };
  },
  saveAs: null,
  handedOver: null,
  recent: { list: async () => [{ id: 'r', name: 'gone.sacm' }], remember: async () => undefined, open: () => new Promise<OpenedFile | null>((resolve) => (chosen = resolve)) },
  recovery: { found: async () => null, keep: async () => ({ result: 'kept' }) },
} as unknown as Core;
const start = async () => core;
const each = (id: string, pattern: object | null = null) => ({ id, answers: null, pattern, status: { status: 'open' }, state: 'current', changes: [{ command: 'setPublic', elements: [{ id: 'G1' }], created: [], texts: [] }] });
const review = { open: null, findings: [], proposals: [each('P1'), each('P2'), each('P3', { name: 'A pattern' })] } as unknown as Review;

const setSelected = vi.fn();
let root: Root;
let doc: CaseDocument;
let hook: ReturnType<typeof useProposals>;
function Page() {
  doc = useDocument(start, 'en', 'en');
  const { diagram, history, opened } = doc;
  hook = useProposals({
    core: doc.core,
    opened,
    diagram,
    history,
    review,
    named: null,
    termName: (() => null) as never,
    setSelected,
    showNode: () => undefined,
    guardSettled: (then) => then(),
    followEdit: () => undefined,
    t: (key) => key,
    proposing: { id: history?.proposal, revision, commands: 1, added: [], changed: [], after: null } as unknown as Proposing,
    sayAt: () => undefined,
    doc,
  });
  return null;
}
const settle = () => act(async () => new Promise((resolve) => setTimeout(resolve, 20)));
const open = async (name: string) => {
  await act(async () => doc.openFile(new File(['<case/>'], name)));
  await settle();
  expect(doc.fileName).toBe(name);
};
const preview = async (id: string) => {
  await act(async () => void hook.proposalActions.preview(id, null));
  await settle();
  expect(hook.proposalOpen).toBe(id);
};
/** Does `what` in the first case, and opens the other while the answer of `call` is waited for. */
const overtaken = async (call: string, what: () => unknown) => {
  told = [];
  let answer: () => void = () => undefined;
  waits = { call, until: new Promise((resolve) => (answer = resolve)) };
  await act(async () => void what());
  await settle();
  expect(waits, 'the call was made').toBeNull();
  await open('other.sacm');
  await act(async () => answer());
  await settle();
};
const toTheOther = () => told.filter((each) => each.startsWith('other'));

beforeEach(async () => {
  setSelected.mockClear();
  revision = 1;
  proposal = null;
  waits = null;
  refuses = false;
  told = [];
  held = '';
  root = createRoot(document.createElement('div'));
  await act(async () => root.render(<Page />));
  await open('first.sacm');
});
afterEach(() => act(async () => root.unmount()));

it('accepts in the case it began in, closing the proposal shown first', async () => {
  await preview('P1');
  told = [];
  await act(async () => void hook.acceptProposal('P1', false));
  await settle();
  expect(told).toEqual(['first.sacm: close', 'first.sacm: accept P1']);
});

it('does not send an accept to the case opened while the proposal closes', async () => {
  await preview('P1');
  let accepted: unknown = 'not answered';
  await overtaken('diagram', () => hook.proposalActions.acceptNow('P1').then((said) => (accepted = said)));
  expect(told).toEqual(['first.sacm: close']);
  expect(accepted).toBeNull();
});

it('does not send an accept, or a chain’s, to the case opened while its marks are read', async () => {
  await overtaken('element', () => hook.acceptChain(['P1', 'P2'], false));
  await open('first.sacm');
  await overtaken('element', () => hook.acceptProposal('P1', false));
  expect(told).toEqual([]);
});

it('does not open the proposal again in the case opened while its accept was refused', async () => {
  await preview('P1');
  refuses = true;
  await overtaken('element', () => hook.acceptProposal('P1', false));
  expect(toTheOther()).toEqual([]);
});

it('does not send a rejection to the case opened while the proposal closes', async () => {
  await preview('P1');
  await overtaken('diagram', () => hook.rejectProposal('P1', ''));
  expect(told).toEqual(['first.sacm: close']);
});

it('does not reject those built on it in the case opened after the first', async () => {
  await overtaken('reject', () => hook.rejectProposal('P1', '', ['P2']));
  expect(told).toEqual(['first.sacm: reject P1']);
  expect(doc.state.kind).toBe('result');
});

it('does not show in the case opened the proposal chosen in the one before', async () => {
  await preview('P1');
  await overtaken('diagram', () => hook.proposalActions.preview('P2', null));
  expect(told).toEqual(['first.sacm: close']);
  await open('first.sacm');
  await overtaken('history', () => hook.proposalActions.preview('P2', null));
  expect(toTheOther()).toEqual([]);
});

it('does not reopen a decided proposal in the case opened meanwhile', async () => {
  await overtaken('history', () => hook.proposalActions.reopen('P1'));
  expect(told).toEqual([]);
});

it('does not open an accepted pattern in place of the case opened meanwhile', async () => {
  await overtaken('pattern', () => hook.acceptProposal('P3', false));
  expect(told).toEqual(['first.sacm: accept pattern P3']);
});

it('undoes no decision, nor anything else, in the case opened meanwhile', async () => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  await settle();
  let undone: boolean | null = null;
  await overtaken('diagram', () => hook.undoDecision().then((said) => (undone = said)));
  expect(told).toEqual(['first.sacm: close']);
  // True: the page undoes nothing itself.
  expect(undone).toBe(true);
});

describe('while the core may be given another file', () => {
  const ways = [
    ['the open dialog is cancelled', () => doc.chooseFile(() => undefined)],
    ['a recent file is no longer there', () => doc.openRecent('r')],
  ] as const;
  const decisions = [
    ['an accept', () => hook.proposalActions.acceptNow('P1'), 'accept P1'],
    ['a rejection', () => hook.proposalActions.rejectNow('P1'), 'reject P1'],
  ] as const;
  /** Does `what` with the proposal shown, and asks for a file, by `way`, before the proposal has closed. */
  const asking = async (way: () => void, what: () => unknown) => {
    await preview('P1');
    told = [];
    let answer: () => void = () => undefined;
    waits = { call: 'diagram', until: new Promise((resolve) => (answer = resolve)) };
    await act(async () => void what());
    await settle();
    await act(async () => way());
    await act(async () => answer());
    await settle();
    expect(told).toEqual(['first.sacm: close']);
  };

  for (const [cancelled, way] of ways) {
    for (const [name, decide, made] of decisions) {
      it(`${name} waits, and is made once ${cancelled}`, async () => {
        let said: unknown = null;
        await asking(way, () => decide().then((each) => (said = each)));
        await act(async () => chosen(null));
        await settle();
        expect(told).toEqual(['first.sacm: close', `first.sacm: ${made}`]);
        expect(said).toMatchObject({ ids: ['P1'] });
        expect(doc.fileName).toBe('first.sacm');
      });
    }
  }

  it('neither is made once the dialog gives another case', async () => {
    for (const [, decide] of decisions) {
      let said: unknown = 'not answered';
      await asking(ways[0][1], () => decide().then((each) => (said = each)));
      await act(async () => {
        held = 'other.sacm';
        revision = 1;
        proposal = null;
        chosen({ name: 'other.sacm', result: { result: 'opened', revision } } as unknown as OpenedFile);
      });
      await settle();
      expect(doc.fileName).toBe('other.sacm');
      expect(told).toEqual(['first.sacm: close']);
      expect(said).toBeNull();
      await open('first.sacm');
    }
  });

  it('the review is not changed, and that is said, until the dialog is cancelled', async () => {
    const changes = () => Promise.all([hook.proposalActions.setWhy('P1', 'why'), hook.proposalActions.remake('P1')]);
    told = [];
    await act(async () => doc.chooseFile(() => undefined));
    let words: unknown;
    await act(async () => void hook.acceptProposal('P3', false));
    await act(async () => void (words = await changes()));
    expect(told).toEqual([]);
    expect(words).toEqual(['reviewNotAnswered', 'reviewNotAnswered']);
    await act(async () => chosen(null));
    // The accept of a pattern says it on the status line, once this is still its case.
    expect(doc.state).toMatchObject({ kind: 'editRefused', code: 'AF-REVIEW-011' });
    await act(async () => void (words = await changes()));
    expect(told).toEqual(['first.sacm: why P1', 'first.sacm: remake P1']);
    expect(words).toEqual([null, null]);
  });
});
