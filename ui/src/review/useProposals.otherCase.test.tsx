// @vitest-environment happy-dom
//
// What is done with a proposal in several steps, when another case is opened
// between them (#1775): ids begin at P1 in every case, so a step sent then
// would reach the other case's proposal of the same id.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Core, OpenedFile, Proposing, Review } from '../core/Core';
import { useReview } from '../document/reads';
import { useDocument, type CaseDocument } from '../document/useDocument';
import { useProposals } from './useProposals';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let revision: number;
let proposal: string | null;
/** The next answer of the call named waits for this, given when it is asked. */
let waits: { call: string; until: Promise<void> } | null;
let refuses: boolean;
/** The proposal the core does not reject. */
let keeps: string | null;
/** An element cannot be read. */
let unread: boolean;
/** What the core was told, each with the case it held then. */
let told: string[];
let held: string;
/** Answers the open dialog, or the recent file asked for: the file chosen, or null for one cancelled or no longer there. */
let chosen: (file: OpenedFile | null) => void;
/** Fails it: the file could not be read. */
let failed: () => void;
const choosing = () =>
  new Promise<OpenedFile | null>((resolve, reject) => {
    chosen = resolve;
    failed = () => reject(new Error('file-unreadable'));
  });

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
    if (unread) throw new Error('core-serialize');
    return { public: false, publicIn: [] };
  },
  review: async () => {
    await waited('review');
    return review;
  },
  startProposal: async () => {
    say('start');
    return showing('P9');
  },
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
    if (refuses) {
      await waited('refusal');
      return { result: 'refused', code: 'AF-REVIEW-014' };
    }
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
  },
  acceptChain: async (ids: string[]) => {
    say(`accept chain ${ids.join(' ')}`);
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: [], deleted: [] };
  },
  rejectProposal: async (id: string) => {
    say(`reject ${id}`);
    if (proposal !== null) return { result: 'refused', code: 'AF-REVIEW-016', arguments: [] };
    await waited(`reject ${id}`);
    await waited('reject');
    if (id === keeps) return { result: 'refused', code: 'AF-REVIEW-015', arguments: [id] };
    return done;
  },
  reopenProposal: async (id: string) => {
    say(`reopen ${id}`);
    return done;
  },
  acceptPatternProposal: async (id: string) => {
    say(`accept pattern ${id}`);
    await waited('pattern');
    if (refuses) return { result: 'refused', code: 'AF-REVIEW-014', arguments: [] };
    return done;
  },
  openProposedPattern: async (_name: string, id: string) => {
    say(`open pattern ${id}`);
    return { result: 'opened', revision };
  },
  setText: async () => {
    say('text');
    revision += 1;
    return { result: 'applied', revision, element: null, created: [], changed: ['G1'], deleted: [] };
  },
  removeProposal: async (id: string) => {
    say(`remove ${id}`);
    return showing(proposal);
  },
  setProposalWhy: async (id: string) => {
    say(`why ${id}`);
    return done;
  },
  remakeProposal: async (id: string) => {
    say(`remake ${id}`);
    return done;
  },
  openDialog: choosing,
  undo: async (asked: number | null) => {
    say('undo');
    undoneAt = asked;
    return { result: 'refused', code: 'AF-EDIT-008' };
  },
  saveAs: null,
  handedOver: null,
  recent: { list: async () => [{ id: 'r', name: 'gone.sacm' }], remember: async () => undefined, open: choosing },
  recovery: { found: async () => null, keep: async () => ({ result: 'kept' }) },
} as unknown as Core;
const start = async () => core;
/** The revision the last undo was asked at. */
let undoneAt: number | null | undefined;
const each = (id: string, pattern: object | null = null) => ({ id, answers: [], pattern, status: { status: 'open' }, state: 'current', changes: [{ command: 'setPublic', elements: [{ id: 'G1' }], created: [], texts: [] }] });
const review = { open: null, findings: [], proposals: [each('P1'), each('P2'), each('P3', { name: 'A pattern' })] } as unknown as Review;

const setSelected = vi.fn();
const showNode = vi.fn();
let root: Root;
let doc: CaseDocument;
let hook: ReturnType<typeof useProposals>;
/** Nothing to ask: what is accepted is recorded, and it goes on. */
const guardSettled: Parameters<typeof useProposals>[0]['guardSettled'] = (then, accepts) => (accepts ? void accepts.make(() => true).then((made) => made && then()) : then());
function Page() {
  doc = useDocument(start, 'en', 'en');
  const { diagram, history, opened } = doc;
  // Which review the page shows: the one read last, as in the application.
  const { reviews } = useReview(doc.core, diagram, doc.problems?.reviewRevision ?? null, opened, doc.rebased, doc.reviewsNow);
  hook = useProposals({
    reviews,
    core: doc.core,
    opened,
    diagram,
    history,
    review,
    recording: { now: () => 'Ana', ask: async () => 'Ana' },
    termName: (() => null) as never,
    setSelected,
    showNode,
    guardSettled,
    followEdit: () => undefined,
    t: (key) => key,
    proposing: { id: history?.proposal, revision, commands: 1, added: [], changed: [], after: null } as unknown as Proposing,
    sayAt: () => undefined,
    chosen: null,
    onReopened: () => undefined,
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
  showNode.mockClear();
  revision = 1;
  proposal = null;
  waits = null;
  refuses = false;
  keeps = null;
  unread = false;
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
  await act(async () => void hook.proposalActions.acceptNow('P1'));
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

it('does not send an accept to the case opened while its marks are read', async () => {
  await overtaken('element', () => void hook.proposalActions.acceptNow('P1'));
  expect(told).toEqual([]);
});

it('does not send a chain’s accept to the case opened while its marks are read', async () => {
  await overtaken('element', () => hook.acceptChain(['P1', 'P2'], []));
  expect(told).toEqual([]);
});

it('does not open the proposal again in the case opened while its accept was refused', async () => {
  await preview('P1');
  refuses = true;
  await overtaken('refusal', () => void hook.proposalActions.acceptNow('P1'));
  expect(told).toEqual(['first.sacm: close', 'first.sacm: accept P1']);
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
  await overtaken('diagram', () => hook.proposalActions.preview('P2', 'G2'));
  expect(told).toEqual(['first.sacm: close']);
  await open('first.sacm');
  await overtaken('history', () => hook.proposalActions.preview('P2', 'G2'));
  expect(toTheOther()).toEqual([]);
  expect(showNode).not.toHaveBeenCalled();
});

it('does not reopen a decided proposal in the case opened meanwhile', async () => {
  await overtaken('history', () => hook.proposalActions.reopen('P1'));
  expect(told).toEqual([]);
});

it('does not open an accepted pattern in place of the case opened meanwhile', async () => {
  await overtaken('pattern', () => void hook.proposalActions.acceptNow('P3'));
  expect(told).toEqual(['first.sacm: accept pattern P3']);
});

it('undoes no decision, nor anything else, in the case opened meanwhile', async () => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  await settle();
  let undone: boolean | 'notMade' | null = null;
  await overtaken('diagram', () => hook.undoDecision().then((said) => (undone = said)));
  expect(told).toEqual(['first.sacm: close']);
  // Not false: the page undoes nothing itself.
  expect(undone).toBe('notMade');
});

describe('while another review of the case is being opened (#1783)', () => {
  let answer: (opened: object | null) => void;
  const opens = () =>
    doc.openReview(
      () =>
        new Promise((resolve) => {
          answer = resolve as typeof answer;
        }) as never,
      () => undefined,
    );
  const another = { result: 'opened', revision: 2, findings: 0, marks: 0, proposals: 1, stale: 0, orphaned: 0 };
  for (const [name, decide, made] of [
    ['an accept', () => void hook.proposalActions.acceptNow('P1'), 'accept P1'],
    ['a rejection', () => void hook.proposalActions.rejectNow('P1'), 'reject P1'],
    ['a pattern’s accept', () => void hook.proposalActions.acceptNow('P3'), 'accept pattern P3'],
  ] as const) {
    it(`${name} does not reach the proposal of that id in the one opened`, async () => {
      await act(async () => void opens());
      told = [];
      await act(async () => decide());
      await settle();
      revision = 2;
      await act(async () => answer(another));
      await settle();
      expect(doc.state.kind).toBe('reviewOpened');
      expect(told).toEqual([]);
    });

    it(`${name} is made once, and nothing before, when none is opened`, async () => {
      await act(async () => void opens());
      told = [];
      await act(async () => decide());
      await settle();
      expect(told).toEqual([]);
      await act(async () => answer(null));
      await settle();
      expect(told).toEqual([`first.sacm: ${made}`, ...(made === 'accept pattern P3' ? ['first.sacm: open pattern P3'] : [])]);
    });
  }

  const opened = () => act(async () => void doc.openReview(async () => ((revision += 1), { ...another, revision }) as never, () => undefined));

  it('an accept that reads its elements as a review is asked for ends, and so does the opening', async () => {
    let answered: () => void = () => undefined;
    waits = { call: 'element', until: new Promise((resolve) => (answered = resolve)) };
    let accepted: unknown = 'not answered';
    await act(async () => void hook.proposalActions.acceptNow('P1').then((said) => (accepted = said)));
    await settle();
    expect(waits, 'its elements are read').toBeNull();
    told = [];
    await act(async () => void opens());
    await act(async () => answered());
    await settle();
    expect(told).toEqual(['first.sacm: accept P1']);
    await act(async () => answer({ ...another, revision }));
    await settle();
    expect(accepted).not.toBe('not answered');
    expect(doc.state.kind).toBe('reviewOpened');
  });

  it('one never answered in a case holds up no decision in the next', async () => {
    await act(async () => void opens());
    await open('other.sacm');
    told = [];
    await act(async () => void hook.proposalActions.acceptNow('P1'));
    await settle();
    expect(told).toEqual(['other.sacm: accept P1']);
  });

  for (const [name, ask, confirm] of [
    ['chain', 'acceptChain', () => hook.acceptChain(['P1', 'P2'], [])],
    ['rejection', 'reject', () => void hook.rejectProposal('P1', '')],
  ] as const) {
    it(`the ${name} confirmed for the review before is not of the one opened since`, async () => {
      await act(async () => hook.proposalActions[ask]('P1'));
      expect(hook.deciding).not.toBeNull();
      const asked = confirm;
      // The new review is not read yet: the page still shows the one before.
      let read: () => void = () => undefined;
      waits = { call: 'review', until: new Promise((resolve) => (read = resolve)) };
      await opened();
      await settle();
      told = [];
      await act(async () => asked());
      await settle();
      expect(told).toEqual([]);
      await act(async () => read());
      await settle();
      expect(told).toEqual([]);
      // Of the one shown now, it is made.
      await act(async () => void hook.proposalActions.rejectNow('P1'));
      await settle();
      expect(told).toEqual(['first.sacm: reject P1']);
    });
  }

  it('a question about a proposal of the review before closes once the one opened is shown', async () => {
    await act(async () => hook.proposalActions.reject('P1'));
    await opened();
    await settle();
    expect(hook.deciding).toBeNull();
  });

  for (const [name, does] of [
    ['a proposal started', () => hook.startProposal('F1', null)],
    ['a proposal closed', () => hook.closeProposal('P1')],
    ['a reason', () => void hook.proposalActions.setWhy('P1', 'why')],
    ['a proposal made again', () => void hook.proposalActions.remake('P1')],
    ['a removal', () => void hook.proposalActions.remove('P1')],
  ] as const) {
    it(`${name} from the review before does not reach the one opened`, async () => {
      waits = { call: 'review', until: new Promise(() => undefined) };
      await opened();
      await settle();
      told = [];
      await act(async () => does());
      await settle();
      expect(told).toEqual([]);
    });
  }
});

it('a proposal decided twice while another file may be opening is decided once, as first asked (#1783)', async () => {
  for (const [first, second, made] of [
    [() => void hook.proposalActions.acceptNow('P1'), () => void hook.proposalActions.acceptNow('P1'), 'accept P1'],
    [() => void hook.rejectProposal('P1', ''), () => hook.acceptChain(['P2', 'P1'], []), 'reject P1'],
    [() => void hook.proposalActions.acceptNow('P3'), () => void hook.rejectProposal('P3', ''), 'accept pattern P3'],
  ] as const) {
    if (doc.fileName !== 'first.sacm') await open('first.sacm');
    told = [];
    await act(async () => doc.chooseFile(() => undefined));
    await act(async () => {
      first();
      second();
    });
    await act(async () => chosen(null));
    await settle();
    expect(told.filter((each) => !each.includes('open pattern'))).toEqual([`first.sacm: ${made}`]);
    // Answered, it can be asked again.
    told = [];
    await act(async () => first());
    await settle();
    expect(told.filter((each) => !each.includes('open pattern'))).toEqual([`first.sacm: ${made}`]);
  }
});

describe('a preview waits for every decision on its way (#1803)', () => {
  const held = (call: string) => {
    let answer: () => void = () => undefined;
    waits = { call, until: new Promise((resolve) => (answer = resolve)) };
    return () => act(async () => answer());
  };
  const asks = async (does: () => unknown) => {
    await act(async () => void does());
    await settle();
  };

  it('one of another proposal, asked before the last', async () => {
    const answer = held('reject');
    await asks(() => hook.proposalActions.rejectNow('P1'));
    await asks(() => hook.proposalActions.rejectNow('P3'));
    await asks(() => hook.proposalActions.preview('P2', null));
    expect(told).not.toContain('first.sacm: open P2');
    await answer();
    await settle();
    expect(told.at(-1)).toBe('first.sacm: open P2');
  });

  for (const taken of [true, false]) {
    it(`the accept of a pattern, which is ${taken ? 'opened in place of the case' : 'refused'}`, async () => {
      refuses = !taken;
      const answer = held('pattern');
      await asks(() => void hook.proposalActions.acceptNow('P3'));
      await asks(() => hook.proposalActions.preview('P2', null));
      expect(told).toEqual(['first.sacm: accept pattern P3']);
      await answer();
      await settle();
      expect(told.slice(1)).toEqual([taken ? 'first.sacm: open pattern P3' : 'first.sacm: open P2']);
    });
  }

  it('one asked while it waits for another', async () => {
    const first = held('reject P1');
    await asks(() => hook.proposalActions.rejectNow('P1'));
    await asks(() => hook.proposalActions.preview('P2', null));
    const second = held('reject P3');
    await asks(() => hook.proposalActions.rejectNow('P3'));
    await first();
    await settle();
    expect(told).toEqual(['first.sacm: reject P1', 'first.sacm: reject P3']);
    await second();
    await settle();
    expect(told.at(-1)).toBe('first.sacm: open P2');
  });

  it('one asked while it reads what is open, or closes that', async () => {
    for (const call of ['history', 'diagram']) {
      if (call === 'diagram') await preview('P1');
      told = [];
      const read = held(call);
      await asks(() => hook.proposalActions.preview('P2', null));
      expect(told).toEqual(call === 'history' ? [] : ['first.sacm: close']);
      const answer = held('reject');
      await asks(() => hook.proposalActions.rejectNow('P3'));
      await read();
      await settle();
      expect(told.at(-1)).toBe('first.sacm: reject P3');
      await answer();
      await settle();
      expect(told.at(-1)).toBe('first.sacm: open P2');
      await asks(() => hook.proposalActions.preview(null, null));
    }
  });

  it('an accept of the one shown, asked while it reads what is open, which closes it itself', async () => {
    await preview('P1');
    told = [];
    const read = held('history');
    await asks(() => hook.proposalActions.preview('P2', null));
    const answer = held('element');
    let accepted: unknown = null;
    await act(async () => {
      void hook.proposalActions.acceptNow('P1').then((said) => (accepted = said));
      await read();
    });
    await settle();
    await answer();
    await settle();
    expect(told).toEqual(['first.sacm: close', 'first.sacm: accept P1', 'first.sacm: open P2']);
    expect(accepted).not.toBeNull();
  });

  it('one asked while another preview is on its way', async () => {
    await preview('P2');
    const drawn = held('diagram');
    await asks(() => hook.proposalActions.preview(null, null));
    const answer = held('reject');
    await asks(() => hook.proposalActions.rejectNow('P1'));
    await asks(() => hook.proposalActions.preview('P3', null));
    await drawn();
    await settle();
    expect(told).toContain('first.sacm: reject P1');
    expect(told).not.toContain('first.sacm: open P3');
    await answer();
    await settle();
    expect(told.at(-1)).toBe('first.sacm: open P3');
  });
});

for (const [what, begun] of [
  ['a preview', () => void hook.proposalActions.preview('P1', null)],
  ['an accept', () => void hook.proposalActions.acceptNow('P1')],
] as const) {
  it(`${what} never drawn in one case holds up no preview in the next`, async () => {
    waits = { call: 'diagram', until: new Promise(() => undefined) };
    await act(async () => begun());
    await settle();
    expect(waits).toBeNull();
    await open('other.sacm');
    await preview('P2');
  });
}

it('a preview of one case drawn late does not take over one asked in the next', async () => {
  let answer: () => void = () => undefined;
  waits = { call: 'diagram', until: new Promise((resolve) => (answer = resolve)) };
  await act(async () => void hook.proposalActions.preview('P1', null));
  await settle();
  await open('other.sacm');
  told = [];
  await act(async () => {
    void hook.proposalActions.preview('P2', null);
    answer();
  });
  await settle();
  expect(told).toEqual(['other.sacm: open P2']);
});

it('a node wanted of a proposal never drawn is not shown in the next case', async () => {
  waits = { call: 'diagram', until: new Promise(() => undefined) };
  await act(async () => void hook.proposalActions.preview('P9', 'G7'));
  await settle();
  await open('other.sacm');
  await act(async () => hook.startProposal(null, null));
  await settle();
  expect(hook.proposalOpen).toBe('P9');
  expect(showNode).not.toHaveBeenCalled();
});

it('an undo of a decision whose history is not answered goes on to no other change, and is there to be asked again (#1929)', async () => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  await settle();
  told = [];
  const undone = async () => {
    let answer: boolean | 'notMade' | null = null;
    await act(async () => void hook.undoDecision().then((said) => (answer = said)));
    await settle();
    return answer;
  };
  waits = { call: 'history', until: Promise.reject(new Error('gone')) };
  expect(await undone()).toBe('notMade');
  expect(told).toEqual([]);
  waits = null;
  expect(await undone()).toBe(true);
  expect(told[0]).toBe('first.sacm: close');
});

it('an undo of a decision refused, or overtaken by another review, is none made and none to follow (#1997)', async () => {
  // The page keeps the first of a call it is given: one stub, whose answer changes.
  const { reopenProposal } = core;
  let refuse = true;
  let holds: Promise<void> | null = null;
  Object.assign(core, {
    reopenProposal: async (id: string) => {
      await holds;
      return refuse ? { result: 'refused', code: 'AF-REVIEW-012', arguments: [] } : reopenProposal(id);
    },
  });
  const decided = async () => {
    await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
    await settle();
    return doc.crossedSince();
  };
  let answer: boolean | 'notMade' | null = null;
  const undo = async () => {
    answer = null;
    await act(async () => void hook.undoDecision().then((said) => (answer = said)));
    await settle();
  };
  try {
    const pressed = await decided();
    await undo();
    expect([answer, pressed()]).toEqual(['notMade', 'user']);
    refuse = false;
    await decided();
    await undo();
    expect(answer).toBe(true);
    // Another review is opened before it is known whether P1 is open again.
    await decided();
    let go: () => void = () => undefined;
    holds = new Promise((resolve) => (go = resolve));
    await undo();
    expect(answer).toBeNull();
    const opened = { result: 'opened', findings: 0, marks: 0, proposals: 1, stale: 0, orphaned: 0 };
    await act(async () => void doc.openReview(async () => ({ ...opened, revision: (revision += 1) }) as never, () => undefined));
    await settle();
    await act(async () => go());
    await settle();
    expect(answer).toBe('notMade');
  } finally {
    Object.assign(core, { reopenProposal });
  }
});

it.each([
  ['another is previewed', 'P3', true, (): void => void hook.proposalActions.preview('P3', null)],
  [
    'it is closed and a new one started',
    'P9',
    true,
    (): void => {
      hook.closeProposal('P2');
      void doc.proposal((on) => on.startProposal(null, 'Ana', 0), undefined, () => undefined);
    },
  ],
  ['it is edited', 'P2', false, (): void => void doc.setText('G1', 'statement', 'new', 'goal', () => undefined)],
] as const)('an undo of a decision closes no proposal where, while it waited, %s (#1997)', async (_what, open, crossed, meanwhile) => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  await settle();
  let answer: () => void = () => undefined;
  // Answered of P2, and told once P3 is shown.
  waits = { call: 'history', until: new Promise((resolve) => (answer = resolve)) };
  let undone: boolean | 'notMade' | null = null;
  const pressed = doc.done();
  await act(async () => void hook.undoDecision(() => doc.done() === pressed).then((said) => (undone = said)));
  await settle();
  expect(undone).toBeNull();
  await act(async () => meanwhile());
  await settle();
  expect(proposal).toBe(open);
  told = [];
  await act(async () => answer());
  await settle();
  expect(undone).toBe('notMade');
  expect(told).toEqual([]);
  expect(proposal).toBe(open);
  expect(doc.state).toEqual(crossed ? { kind: 'notUndone', crossed } : { kind: 'notUndone' });
});

it('an undo of a decision is made though an agent filed while it waited (#1997)', async () => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  await settle();
  let answer: () => void = () => undefined;
  waits = { call: 'history', until: new Promise((resolve) => (answer = resolve)) };
  let undone: boolean | 'notMade' | null = null;
  await act(async () => void hook.undoDecision().then((said) => (undone = said)));
  await settle();
  await act(async () => doc.reviewChanged());
  await settle();
  told = [];
  await act(async () => answer());
  await settle();
  expect(undone).toBe(true);
  expect(told.slice(0, 2)).toEqual(['first.sacm: close', 'first.sacm: reopen P1']);
});

it('an undo of an accept is asked at the revision its proposal was closed at (#1949)', async () => {
  await act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalAccepted', ids: ['P1'] }));
  await settle();
  let closedAt: number | null = null;
  const { closeProposal } = core;
  Object.assign(core, {
    closeProposal: async (at: number) => {
      const closed = await closeProposal(at);
      if (closed.result === 'shown') closedAt = closed.revision;
      return closed;
    },
  });
  await act(async () => void hook.undoDecision());
  await settle();
  Object.assign(core, { closeProposal });
  expect(closedAt).not.toBeNull();
  expect(undoneAt).toBe(closedAt);
});

it('an undo of a decision never answered in one case leaves the next case its own', async () => {
  const decided = () => act(async () => void hook.proposalActions.preview('P2', null, { kind: 'proposalRejected', ids: ['P1'] }));
  /** Undoes the decision, its closing not drawn until answered. */
  const undoing = async () => {
    let answer: () => void = () => undefined;
    waits = { call: 'diagram', until: new Promise((resolve) => (answer = resolve)) };
    await act(async () => void hook.undoDecision());
    await settle();
    return () => act(async () => answer());
  };
  await decided();
  await settle();
  const first = await undoing();
  await open('other.sacm');
  await decided();
  await settle();
  told = [];
  await undoing();
  expect(told).toEqual(['other.sacm: close']);
  // The first one's end leaves the second one's still on its way.
  await first();
  await settle();
  let again: boolean | 'notMade' | null = null;
  await act(async () => void hook.undoDecision().then((said) => (again = said)));
  expect(again).toBe('notMade');
});

it('a preview asked for and replaced before it is begun closes and shows nothing', async () => {
  await preview('P1');
  told = [];
  showNode.mockClear();
  let answer: () => void = () => undefined;
  waits = { call: 'history', until: new Promise((resolve) => (answer = resolve)) };
  await act(async () => void hook.proposalActions.preview('P2', 'G2'));
  await act(async () => void hook.proposalActions.preview('P1', 'G1'));
  await act(async () => answer());
  await settle();
  expect(told).toEqual([]);
  waits = { call: 'history', until: new Promise((resolve) => (answer = resolve)) };
  await act(async () => void hook.proposalActions.preview('P1', 'G2'));
  await act(async () => void hook.proposalActions.preview('P1', 'G1'));
  await act(async () => answer());
  await settle();
  expect(showNode.mock.calls).toEqual([['G1'], ['G1']]);
});

it('a proposal started in one case and never drawn lets another be started in the next', async () => {
  waits = { call: 'diagram', until: new Promise(() => undefined) };
  await act(async () => hook.startProposal(null, null));
  await settle();
  await open('other.sacm');
  told = [];
  await act(async () => hook.startProposal(null, null));
  await settle();
  expect(told).toEqual(['other.sacm: start']);
});

describe('while the core may be given another file', () => {
  const refusedFile = { name: 'other.sacm', result: { result: 'refused', code: 'SACM-READ-001', arguments: [] } } as unknown as OpenedFile;
  const opened = { name: 'other.sacm', result: { result: 'opened', revision: 1 } } as unknown as OpenedFile;
  const dialog = () => doc.chooseFile(() => undefined);
  const recent = () => doc.openRecent('r');
  // Whether the case stays open after it, when what was decided is made.
  const outcomes = [
    ['the open dialog is cancelled', dialog, () => chosen(null), true],
    ['a recent file is no longer there', recent, () => chosen(null), true],
    ['the file chosen is refused', dialog, () => chosen(refusedFile), false],
    ['the recent file is refused', recent, () => chosen(refusedFile), false],
    ['the file chosen cannot be read', dialog, () => failed(), false],
    ['the recent file cannot be read', recent, () => failed(), false],
    ['another case is opened', dialog, () => chosen(opened), false],
  ] as const;
  const decisions = [
    ['an accept', () => void hook.proposalActions.acceptNow('P1'), ['accept P1']],
    ['a chain’s accept', () => hook.acceptChain(['P1', 'P2'], []), ['accept chain P1 P2']],
    ['a rejection', () => void hook.proposalActions.rejectNow('P1'), ['reject P1']],
    ['a pattern’s accept', () => void hook.proposalActions.acceptNow('P3'), ['accept pattern P3', 'open pattern P3']],
  ] as const;
  for (const [outcome, way, ends, stays] of outcomes) {
    for (const [name, decide, made] of decisions) {
      it(`${name} is ${stays ? 'made once' : 'not made when'} ${outcome}`, async () => {
        told = [];
        await act(async () => way());
        await act(async () => decide());
        await settle();
        expect(told).toEqual([]);
        await act(async () => ends());
        await settle();
        expect(told).toEqual(stays ? made.map((each) => `first.sacm: ${each}`) : []);
      });
    }
    it(`the one shown, decided while it is open, is ${stays ? 'closed and decided once' : 'left when'} ${outcome}`, async () => {
      for (const [, decide, made] of [decisions[0], decisions[2]]) {
        if (doc.fileName !== 'first.sacm') await open('first.sacm');
        await preview('P1');
        told = [];
        await act(async () => way());
        await act(async () => decide());
        await settle();
        expect(told).toEqual([]);
        await act(async () => ends());
        await settle();
        expect(told).toEqual(stays ? ['first.sacm: close', ...made.map((each) => `first.sacm: ${each}`)] : []);
      }
    });
    it(`the one shown, closed to be decided, is ${stays ? 'decided once' : 'left when'} ${outcome}`, async () => {
      for (const [, decide, made] of [decisions[0], decisions[2]]) {
        if (doc.fileName !== 'first.sacm') await open('first.sacm');
        await preview('P1');
        told = [];
        let answer: () => void = () => undefined;
        waits = { call: 'diagram', until: new Promise((resolve) => (answer = resolve)) };
        await act(async () => decide());
        await settle();
        await act(async () => way());
        await act(async () => answer());
        await settle();
        expect(told).toEqual(['first.sacm: close']);
        await act(async () => ends());
        await settle();
        expect(told).toEqual(['first.sacm: close', ...(stays ? made.map((each) => `first.sacm: ${each}`) : [])]);
      }
    });
  }

  it('the review is not changed, and that is said, until the dialog is cancelled', async () => {
    const changes = () => Promise.all([hook.proposalActions.setWhy('P1', 'why'), hook.proposalActions.remake('P1')]);
    told = [];
    await act(async () => dialog());
    let words: unknown;
    await act(async () => void (words = await changes()));
    expect(told).toEqual([]);
    expect(words).toEqual(['reviewNotAnswered', 'reviewNotAnswered']);
    await act(async () => chosen(null));
    await act(async () => void (words = await changes()));
    expect(told).toEqual(['first.sacm: why P1', 'first.sacm: remake P1']);
    expect(words).toEqual([null, null]);
  });
});

it('says which of those built on a proposal were not rejected with it (#1799)', async () => {
  keeps = 'P2';
  await act(async () => void hook.rejectProposal('P1', '', ['P2', 'P3']));
  await settle();
  expect(doc.state).toEqual({ kind: 'proposalRejected', ids: ['P1', 'P3'], refused: [{ id: 'P2', code: 'AF-REVIEW-015' }] });
});

it('says when what an accept did to the modules’ sharing could not be read (#1799)', async () => {
  await act(async () => void hook.proposalActions.acceptNow('P1'));
  await settle();
  expect(doc.state).toMatchObject({ kind: 'proposalAccepted', ids: ['P1'] });
  expect(doc.state).not.toHaveProperty('sharingUnread');
  unread = true;
  await act(async () => void hook.proposalActions.acceptNow('P2'));
  await settle();
  expect(doc.state).toMatchObject({ kind: 'proposalAccepted', ids: ['P2'], sharingUnread: true });
});
