// @vitest-environment happy-dom
//
// The Review tab's findings (#1031): each row two lines, the problem's first
// sentence and the marks; in the By-element order, rows under their
// element's heading; and the detail in the decided order. The browser checks
// are in e2e/findings-list.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Review, ReviewFinding, ReviewProposal } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { findingMarks, ReviewPanel, type ReviewActions } from './ReviewPanel';
import type { FindingRefusal } from './FindingDialog';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const none = () => {};
const answered = async () => null;
const REMOVED = { removed: true, refusal: null };
const removedNow = async () => REMOVED;

const finding = (id: string, node: string, more: Partial<ReviewFinding> = {}): ReviewFinding =>
  ({
    id,
    node: { id: `id-${node}`, identifier: node, kind: 'goal' },
    guidelines: ['CL.1'],
    pass: null,
    problem: 'Vague.',
    repair: null,
    reviewer: null,
    client: null,
    filedAt: 0,
    editedAt: null,
    sccgVersion: '0.11.0',
    filedAgainst: { role: 'claim', identifier: node, statement: [{ lang: null, text: 'Was.' }] },
    profile: 'claim_review',
    status: { status: 'open' },
    state: { state: 'current' },
    amended: [],
    stillApplies: null,
    noLongerApplies: null,
    ...more,
  }) as ReviewFinding;

const findings = [
  finding('F1', 'G2', { problem: 'The claim is vague, e.g. it names no hazard. Nor does its context, as Sn4 shows.', guidelines: ['EV.4', 'CL.3'], doubt: 'undermining', client: 'Claude Code' }),
  finding('F2', 'G1', { problem: 'No evidence for G1' }),
  finding('F3', 'G2', {
    problem: 'Cites the wrong plan.',
    repair: 'Cite the plan of G1.',
    state: { state: 'stale', changes: [{ change: 'statement' }] },
    noLongerApplies: { at: 1, by: null, client: 'Claude Code', reason: 'Fixed.', against: null, standing: 'outOfDate' },
    amended: [{ at: 1, client: 'Claude Code', guidelines: ['CL.1'], problem: 'Cites a plan.', repair: null }],
  }),
];

const proposal = { id: 'P1', answers: ['F3'], status: { status: 'open' }, state: 'current', changes: [], renamed: [], added: [], chain: ['P1'], after: null, client: null, by: null, pattern: null, checking: false, why: null } as unknown as ReviewProposal;

const review = { revision: 1, sccgVersion: '0.11.0', findings, proposals: [proposal], open: null, marks: [], requests: [], requestNodes: [], nextRequest: 'R1' } as unknown as Review;

const actions: ReviewActions = {
  edit: () => null,
  resolve: answered,
  confirmNoLonger: answered,
  confirmAll: () => undefined,
  resolveChallenge: answered,
  recordChallenge: answered,
  reopen: answered,
  confirm: answered,
  remove: removedNow,
  openGuideline: none,
  propose: none,
  proposals: { preview: async () => {}, settle: async () => {}, acceptNow: async () => null, answeredOpen: () => [], leftOpen: () => [], leaveOpen: none, rejectNow: async () => null, reject: none, acceptChain: none, acceptNeeded: none, reopen: answered, remake: answered, remove: removedNow, openPattern: none, setWhy: answered },
};

const identifiers = new Map([
  ['G1', 'id-G1'],
  ['G2', 'id-G2'],
  ['Sn4', 'id-Sn4'],
]);

let host: HTMLElement;
let root: Root;
let shown: string[];

function show(more: Partial<Parameters<typeof ReviewPanel>[0]> = {}, shownReview: Review = review) {
  act(() => root.render(panel(more, shownReview)));
}

function panel(more: Partial<Parameters<typeof ReviewPanel>[0]> = {}, shownReview: Review = review) {
  return (
    <ReviewPanel
      review={shownReview}
      language="en"
      t={t}
      nodeOrder={['id-G1', 'id-G2']}
      reviewable={['id-G1', 'id-G2']}
      passesOf={() => []}
      selected={null}
      onShow={(node) => shown.push(node)}
      reviewer="Ana"
      recording={{ now: () => 'Ana', ask: async () => 'Ana' }}
      onName={none}
      actions={actions}
      words={{
        passName: () => 'Claim review',
        guidelineTitle: (id) => ({ 'CL.1': 'Claims are propositions', 'CL.3': 'Claims are bounded', 'EV.4': 'Evidence is relevant' })[id] ?? null,
        guidelineRule: (id) => (id === 'CL.3' ? 'A claim states its bounds.' : null),
        statement: () => 'The brake is safe.',
        termName: () => null,
        nodeName: (id) => (identifiers.has(id.replace('id-', '')) ? `Goal ${id.replace('id-', '')}` : null),
        identifiers,
      }}
      {...more}
    />
  );
}

const options = () => [...host.querySelectorAll<HTMLElement>('[role="option"]')];
/** What a row's label shows: not the words only a screen reader hears. */
const label = (option: HTMLElement) => {
  const copy = option.querySelector('.datum-list-item-label')?.cloneNode(true) as HTMLElement | undefined;
  copy?.querySelectorAll('.af-visually-hidden').forEach((hidden) => hidden.remove());
  return copy?.textContent ?? '';
};
/** What names a row: its label's words, those only heard too (`aria-labelledby`). */
const named = (option: HTMLElement) =>
  (option.getAttribute('aria-labelledby') ?? '')
    .split(' ')
    .map((id) => document.getElementById(id)?.textContent ?? '')
    .join(' ')
    .trim();
const description = (option: HTMLElement) => document.getElementById(option.getAttribute('aria-describedby') ?? '')?.textContent ?? null;
/** What a screen reader hears of a row's description: not what is hidden from it (`aria-hidden`). */
const heard = (option: HTMLElement) => {
  const copy = document.getElementById(option.getAttribute('aria-describedby') ?? '')?.cloneNode(true) as HTMLElement | undefined;
  copy?.querySelectorAll('[aria-hidden="true"]').forEach((hidden) => hidden.remove());
  return copy?.textContent ?? null;
};
const findingRow = (id: string) => options().find((option) => description(option)?.startsWith(`${id} `))!;

/** Writes `text` in the field that asks how a finding was resolved. */
const type = (text: string) =>
  act(() => {
    const field = host.querySelector<HTMLInputElement>('input[data-testid="review-resolve-note"]')!;
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field, text);
    field.dispatchEvent(new Event('input', { bubbles: true }));
  });

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  shown = [];
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a finding’s row (#1031)', () => {
  it('is its problem’s first sentence, then its marks; the agent’s name is not in it', () => {
    show();
    const row = findingRow('F1');
    expect(label(row)).toBe('The claim is vague, e.g. it names no hazard.');
    // Under its element's heading, by element: the element is not said again.
    expect(description(row)).toBe('F1 · EV.4, CL.3 · before SCCG 0.12 · undermining');
    expect(row.textContent).not.toContain('Claude Code');
    // The description describes the row; the summary names it.
    expect(row.getAttribute('aria-labelledby')).not.toContain(row.getAttribute('aria-describedby'));
    expect(label(findingRow('F2'))).toBe('No evidence for G1');
    expect(description(findingRow('F3'))).toBe('F3 · CL.1 · amended · element changed since filed · note out of date');
    // In another order, it is.
    expect(findingMarks(findings[0]!, t, true)).toBe('F1 · G2 · EV.4, CL.3 · before SCCG 0.12 · undermining · new');
  });
});

describe('a finding’s row’s name (#1104)', () => {
  it('leads with the finding’s id, as people refer to it, while the row shows its summary alone', () => {
    show();
    expect(named(findingRow('F1'))).toBe('F1: The claim is vague, e.g. it names no hazard.');
    expect(label(findingRow('F1'))).toBe('The claim is vague, e.g. it names no hazard.');
    expect(named(findingRow('F2'))).toBe('F2: No evidence for G1');
    // A proposal's row shows its id already: nothing more is said.
    const proposal = options().find((option) => label(option).startsWith('P1 '))!;
    expect(proposal.querySelector('.af-visually-hidden')).toBeNull();
  });

  it('in Japanese too', () => {
    expect(translate('ja', 'reviewRowId', { id: 'F2' })).toBe('F2：');
  });

  it('is not said again by its description, which still shows it (#1117)', () => {
    show();
    expect(description(findingRow('F1'))).toBe('F1 · EV.4, CL.3 · before SCCG 0.12 · undermining');
    expect(heard(findingRow('F1'))).toBe('EV.4, CL.3 · before SCCG 0.12 · undermining');
    expect(heard(findingRow('F3'))).toBe('CL.1 · amended · element changed since filed · note out of date');
  });
});

// #1241: what cannot be done until the checks end is unavailable, and says so.
describe('the actions of a row while the review is checked', () => {
  it.each(['F1', 'F3', 'P1'])('of %s each say why', (id) => {
    // P1 as a pattern to open, not empty: an empty one says that first, and what its actions change is not drawn here.
    const p1 = { ...proposal, pattern: { name: 'Hazards', nameLanguage: null }, chain: ['P0', 'P1'] } as unknown as ReviewProposal;
    show({ freshness: 'checking' }, { ...review, proposals: [p1] } as unknown as Review);
    const row = id === 'P1' ? options().find((option) => label(option).startsWith('P1 '))! : findingRow(id);
    act(() => row.click());
    const actions = [...host.querySelectorAll('[data-testid="review-panel"] button[aria-disabled="true"]')];
    expect(actions.length).toBeGreaterThan(1);
    for (const action of actions) {
      const why = (action.getAttribute('aria-describedby') ?? '').split(' ').map((each) => document.getElementById(each)?.textContent ?? '');
      expect(why.join(' ').trim(), action.textContent ?? '').toBe('Checking…');
    }
  });
});

describe('the panes’ resize watch (#1102)', () => {
  it('is made once for the panes drawn, not again at each render, which would run its repair with no resize', () => {
    // The panes' watch among the others DATUM's parts keep.
    const made: string[] = [];
    const before = globalThis.ResizeObserver;
    globalThis.ResizeObserver = class {
      panes = false;
      observe(target: Element) {
        this.panes = target.classList.contains('af-glossary-body');
        if (this.panes) made.push('observe');
      }
      unobserve() {}
      disconnect() {
        if (this.panes) made.push('disconnect');
      }
    } as unknown as typeof ResizeObserver;
    try {
      show();
      show();
      act(() => findingRow('F1').click());
      expect(made).toEqual(['observe']);
    } finally {
      globalThis.ResizeObserver = before;
    }
  });
});

describe('the panes’ resize watch on a tab not drawn (#1102)', () => {
  it('switches no pane while the tab’s body has no size, as a hidden or collapsed tab has', () => {
    // happy-dom lays nothing out, so the body has no size; the element
    // holding focus is said to be not drawn, as one in a pane hidden is.
    const watched: (() => void)[] = [];
    const before = globalThis.ResizeObserver;
    globalThis.ResizeObserver = class {
      constructor(private readonly call: () => void) {}
      observe(target: Element) {
        if (target.classList.contains('af-glossary-body')) watched.push(this.call);
      }
      unobserve() {}
      disconnect() {}
    } as unknown as typeof ResizeObserver;
    try {
      show();
      act(() => findingRow('F1').click());
      const panes = host.querySelector<HTMLElement>('[data-pane]')!;
      expect(panes.dataset.pane).toBe('list');
      // Focus held in the detail, which a one-pane dock showing the list hides.
      const inDetail = host.querySelector<HTMLElement>('[data-testid="review-detail"] button')!;
      act(() => inDetail.focus());
      expect(document.activeElement).toBe(inDetail);
      inDetail.checkVisibility = () => false;
      expect(watched).toHaveLength(1);
      act(() => watched[0]!());
      expect(panes.dataset.pane).toBe('list');
    } finally {
      globalThis.ResizeObserver = before;
    }
  });
});

describe('a row’s key (#1054)', () => {
  it('is on the row itself, so a row is found by what it shows, not by its place', () => {
    show();
    const keys = options().map((option) => option.querySelector<HTMLElement>('[data-row-key]')?.dataset.rowKey);
    expect(keys).toEqual(['finding:F2', 'finding:F1', 'finding:F3', 'proposal:P1']);
    // The key adds nothing to what is shown or said.
    expect(label(findingRow('F1'))).toBe('The claim is vague, e.g. it names no hazard.');
  });
});

describe('the By-element order (#1031)', () => {
  it('stands the rows under their element’s heading, in the argument’s order, a proposal under the finding it answers', () => {
    show();
    const groups = [...host.querySelectorAll<HTMLElement>('[role="listbox"] [role="group"]')];
    const heading = (group: HTMLElement) => document.getElementById(group.getAttribute('aria-labelledby') ?? '')?.textContent;
    expect(groups.map(heading)).toEqual(['Goal G1', 'Goal G2']);
    const rows = (group: HTMLElement) => [...group.querySelectorAll<HTMLElement>('[role="option"]')].map((option) => description(option)?.split(' ')[0] ?? label(option).split(' ')[0]);
    expect(rows(groups[0]!)).toEqual(['F2']);
    expect(rows(groups[1]!)).toEqual(['F1', 'F3', 'P1']);
    // One list: one Tab stop.
    expect(host.querySelectorAll('[role="listbox"]')).toHaveLength(1);
  });
});

describe('a finding’s detail (#1031)', () => {
  const choose = (id: string) => act(() => findingRow(id).click());
  const order = () => [...host.querySelectorAll<HTMLElement>('[data-testid="review-finding"] [data-section]')].map((part) => part.dataset.section);

  it('says, in order: notices, the problem, the repair, the guidelines, the elements, who filed it, the proposals, the history', () => {
    show();
    choose('F3');
    expect(order()).toEqual(['notices', 'problem', 'repair', 'guidelines', 'elements', 'filed', 'proposals', 'history']);
    // An agent's word and why before all of it (#1929), then what the case says.
    const ids = [...host.querySelectorAll<HTMLElement>('[data-testid="review-finding"] [data-testid]')].map((each) => each.dataset.testid);
    expect(ids[1]).toBe('review-finding-no-longer-applies');
    expect(ids.indexOf('review-finding-no-longer-applies')).toBeLessThan(ids.indexOf('review-finding-statement'));
    expect(ids.indexOf('review-finding-statement')).toBeLessThan(ids.indexOf('review-finding-stale'));
    // The history is collapsed.
    const history = host.querySelector('[data-section="history"]')!;
    expect(history.querySelector('[aria-expanded]')?.getAttribute('aria-expanded')).toBe('false');
  });

  it('leads the problem with its first sentence, then the rest as written', () => {
    show();
    choose('F1');
    expect(host.querySelector('[data-testid="review-finding-summary"]')?.textContent).toBe('The claim is vague, e.g. it names no hazard.');
    expect(host.querySelector('[data-testid="review-finding-problem"]')?.textContent).toBe(findings[0]!.problem);
    // Who filed it is in the detail.
    expect(host.querySelector('[data-testid="review-finding-filed"]')?.textContent).toContain('Claude Code');
  });

  it('gives each guideline’s short rule behind a (?)', () => {
    show();
    choose('F1');
    const items = [...host.querySelectorAll<HTMLElement>('[data-testid="review-finding-guidelines"] li')];
    expect(items.map((item) => item.textContent?.startsWith(item.querySelector('button')?.textContent ?? '?'))).toEqual([true, true]);
    expect(items[1]!.querySelector('[data-testid="review-finding-guideline-rule"]')).not.toBeNull();
    // EV.4 has no short rule here: no (?).
    expect(items[0]!.querySelector('[data-testid="review-finding-guideline-rule"]')).toBeNull();
  });

  it('links the element and the case’s own identifiers the text also names, and no others', () => {
    show();
    choose('F1');
    const also = [...host.querySelectorAll<HTMLElement>('[data-testid="review-finding-also-names"] button')];
    expect(also.map((link) => link.textContent)).toEqual(['Sn4']);
    act(() => also[0]!.click());
    expect(shown).toContain('id-Sn4');
    choose('F3');
    // The repair names G1; the finding's own element is not named again.
    expect([...host.querySelectorAll('[data-testid="review-finding-also-names"] button')].map((link) => link.textContent)).toEqual(['G1']);
    choose('F2');
    // G1 is its own element: nothing else named.
    expect(host.querySelector('[data-testid="review-finding-also-names"]')).toBeNull();
  });

  it('separates the identifiers the text also names as each language does (#1239)', () => {
    const two = { ...review, findings: [finding('F1', 'G2', { problem: 'Neither Sn4 nor G1 shows it.' })] } as Review;
    const said = () => host.querySelector('[data-testid="review-finding-also-names"]')?.textContent;
    show({}, two);
    choose('F1');
    expect(said()).toMatch(/Sn4, G1$/);
    show({ language: 'ja', t: (key, values) => translate('ja', key, values) }, two);
    expect(said()).toMatch(/Sn4、G1$/);
  });
});

describe('Export Findings, by element (#1031)', () => {
  it('writes the findings in the order the list shows them, groups and all', async () => {
    const done = finding('F4', 'G1', { problem: 'Done.', status: { status: 'resolved', at: 2, by: null, note: null } });
    const withDone = { ...review, findings: [...findings, done] } as Review;
    let written: string[] = [];
    const exporting = { ...actions, exportFindings: (listed: readonly ReviewFinding[]) => (written = listed.map((each) => each.id)) };
    // Revealing a finding that is done shows what is done.
    show({ actions: exporting, reveal: { kind: 'finding', id: 'F4' } }, withDone);
    const shown = options().map((option) => description(option)?.split(' ')[0]).filter((id) => id?.startsWith('F'));
    expect(shown).toEqual(['F2', 'F4', 'F1', 'F3']);
    act(() => host.querySelector<HTMLElement>('[data-testid="review-export"]')!.click());
    await act(async () => {});
    const item = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((each) => each.textContent?.includes('Markdown'));
    act(() => item!.click());
    expect(written).toEqual(shown);
  });
});

describe('the keyboard in the list (#1054)', () => {
  it('opens the row Enter is pressed on, not the one chosen in another group', () => {
    const open = finding('C1', 'G1', { problem: 'Open doubt.', doubt: 'undermining' });
    const ended = finding('C2', 'G2', { problem: 'Ended doubt.', doubt: 'undermining', status: { status: 'resolved', at: 2, by: null, note: null, outcome: 'fixed' } as ReviewFinding['status'] });
    // Shown by the Challenges filter with Show done: a list per group, C2 chosen.
    show({ reveal: { kind: 'finding', id: 'C2', filter: 'challenges' } }, { ...review, findings: [open, ended], proposals: [] } as Review);
    expect(host.querySelectorAll('[role="listbox"]')).toHaveLength(2);
    const first = findingRow('C1');
    expect(first.getAttribute('aria-selected')).toBe('false');
    act(() => {
      first.focus();
      first.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    });
    expect(host.querySelector('[data-testid="review-finding"] h3')?.textContent).toContain('C1');
  });
});

describe('a proposal removed (#1054)', () => {
  const waiting = (id: string) => ({ ...proposal, id, answers: [], chain: [id], renamed: [], added: [] }) as unknown as ReviewProposal;
  const before = { ...review, findings: [], proposals: [waiting('P1'), waiting('P2')] } as unknown as Review;
  const after = { ...before, proposals: [waiting('P1')] } as unknown as Review;
  const row = (id: string) => options().find((option) => label(option).startsWith(`${id} `))!;

  /** Chooses P2 and removes it, the core answering `answer` later, not in the click, and the review not read again yet. */
  async function removeP2(removing: ReviewActions, confirming: () => void) {
    show({ actions: removing }, before);
    act(() => row('P2').click());
    await act(async () => {});
    act(() => host.querySelector<HTMLElement>('[data-testid="review-proposal-more"]')!.click());
    await act(async () => {});
    act(() => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((each) => each.textContent?.includes('Remove'))!.click());
    // Outside act, as in the page: renders come after the action's answer.
    const environment = globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean };
    environment.IS_REACT_ACT_ENVIRONMENT = false;
    confirming();
    try {
      host.querySelector<HTMLElement>('[data-testid="review-proposal-remove-confirm"]')!.click();
      await new Promise((resolve) => setTimeout(resolve, 50));
    } finally {
      environment.IS_REACT_ACT_ENVIRONMENT = true;
    }
    await act(async () => {});
  }

  it('chooses the row now in its place only once the review read again no longer holds it, and previews it on that review', async () => {
    const previewed: Array<{ id: string | null; on: string }> = [];
    let shownReview = 'before';
    const removing: ReviewActions = {
      ...actions,
      proposals: {
        ...actions.proposals,
        preview: async (id) => void previewed.push({ id, on: shownReview }),
        remove: async () => {
          await new Promise((resolve) => setTimeout(resolve, 0));
          return REMOVED;
        },
      },
    };
    await removeP2(removing, () => (previewed.length = 0));
    await new Promise((resolve) => setTimeout(resolve, 50));
    await act(async () => {});
    // The review as it was is still shown: nothing is chosen on it.
    expect(previewed).toEqual([]);
    shownReview = 'after';
    show({ actions: removing }, after);
    await act(async () => {});
    expect(row('P1').getAttribute('aria-selected')).toBe('true');
    expect(previewed).toEqual([{ id: 'P1', on: 'after' }]);
  });

  it('changes nothing when the removal was not made, as when the edit was dropped', async () => {
    const removing: ReviewActions = {
      ...actions,
      proposals: {
        ...actions.proposals,
        remove: async () => {
          await new Promise((resolve) => setTimeout(resolve, 0));
          return { removed: false, refusal: null };
        },
      },
    };
    await removeP2(removing, () => {});
    // Still there and chosen, with no refusal said; the review read again changes nothing either.
    show({ actions: removing }, before);
    await act(async () => {});
    expect(row('P2').getAttribute('aria-selected')).toBe('true');
    expect(host.querySelector('[role="alert"]')).toBeNull();
    expect(host.querySelector('[data-testid="review-proposal"] h3')?.textContent).toContain('P2');
  });
});

describe('Accept and open next (RT9)', () => {
  const change = { command: 'setText', elements: [], texts: [], fields: [], created: [] } as unknown as ReviewProposal['changes'][number];
  const one = (id: string, more: Partial<ReviewProposal> = {}) => ({ ...proposal, id, answers: [], chain: [id], renamed: [], added: [], builtOnIt: [], changes: [change], ...more }) as unknown as ReviewProposal;
  const accepted = { status: 'accepted', by: null, at: 1 } as unknown as ReviewProposal['status'];
  const holding = (...proposals: ReviewProposal[]) => ({ ...review, findings: [], proposals }) as unknown as Review;
  const row = (id: string) => options().find((option) => label(option).startsWith(`${id} `))!;
  const button = () => host.querySelector<HTMLElement>('[data-testid="review-proposal-accept-next"]');
  const heading = () => host.querySelector('[data-testid="review-proposal"] h3');
  let asked: string[];
  let previewed: Array<string | null>;
  let settled: string[];
  beforeEach(() => {
    settled = [];
  });
  const accepting = (outcome: 'made' | 'not'): ReviewActions => ({
    ...actions,
    proposals: {
      ...actions.proposals,
      preview: async (id) => void previewed.push(id),
      settle: async (id) => void settled.push(id),
      acceptNow: async (id) => {
        asked.push(id);
        return outcome === 'made' ? { kind: 'proposalAccepted', ids: [id], made: 2 } : null;
      },
    },
  });
  /** Chooses `id` on `before` and accepts it. */
  async function accept(id: string, before: Review, outcome: 'made' | 'not' = 'made') {
    asked = [];
    previewed = [];
    const using = accepting(outcome);
    show({ actions: using }, before);
    act(() => row(id).click());
    await act(async () => {});
    previewed = [];
    act(() => {
      button()!.click();
      button()!.click();
    });
    await act(async () => {});
    return using;
  }

  it('waits for the review read after it, with the next made again, then chooses and previews it', async () => {
    const using = await accept('P1', holding(one('P1'), one('P2')));
    // Two clicks accept once, and nothing is chosen on the review as it was.
    expect(asked).toEqual(['P1']);
    expect(previewed).toEqual([]);
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { checking: true })));
    await act(async () => {});
    expect(previewed).toEqual([]);
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2')));
    await act(async () => {});
    expect(previewed).toEqual(['P2']);
    expect(heading()?.textContent).toContain('P2');
    expect(document.activeElement).toBe(heading());
  });

  it('has the next made again first, and opens it while the others still wait to be (#1926)', async () => {
    const using = await accept('P1', holding(one('P1'), one('P2'), one('P3'), one('P4')));
    const others = [one('P3', { checking: true }), one('P4', { checking: true })];
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { checking: true }), ...others));
    await act(async () => {});
    // Asked for, and not shown until it is made again.
    expect(settled).toEqual(['P2']);
    expect(previewed).toEqual([]);
    expect(heading()?.textContent).toContain('P1');
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2'), ...others));
    await act(async () => {});
    expect(previewed).toEqual(['P2']);
    expect(heading()?.textContent).toContain('P2');
    expect(settled).toEqual(['P2']);
  });

  it('shows the next stale, not previewed, when that is what making it again came to, the others still waiting (#1926)', async () => {
    const using = await accept('P1', holding(one('P1'), one('P2'), one('P3')));
    // As last judged it is current; it is not taken for that.
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { checking: true }), one('P3', { checking: true })));
    await act(async () => {});
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { state: 'stale' }), one('P3', { checking: true })));
    await act(async () => {});
    expect(settled).toEqual(['P2']);
    expect(previewed).toEqual([]);
    expect(heading()?.textContent).toContain('P2');
    expect(host.querySelector('[data-testid="review-proposal-remake"]')).not.toBeNull();
  });

  it('has one built on the accepted one made again first, and passes over one built on another (#1926)', async () => {
    const waiting = { checking: true };
    const using = await accept('P1', holding(one('P1', { builtOnIt: ['P3'] }), one('P3', { after: 'P1' }), one('P2', { after: 'P4' }), one('P4', { builtOnIt: ['P2'] })));
    // The accept leaves P3 built on none; P2, P4's, is not next though listed before it.
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { ...waiting, after: 'P4' }), one('P3', waiting), one('P4', { ...waiting, builtOnIt: ['P2'] })));
    await act(async () => {});
    expect(settled).toEqual(['P3']);
    expect(previewed).toEqual([]);
  });

  it('stays where it is when the accept is refused', async () => {
    const before = holding(one('P1'), one('P2'));
    const using = await accept('P1', before, 'not');
    show({ actions: using }, holding(...before.proposals));
    await act(async () => {});
    expect(previewed).toEqual([]);
    expect(heading()?.textContent).toContain('P1');
  });

  it('chooses a stale next one, which is not previewed', async () => {
    const using = await accept('P1', holding(one('P1'), one('P2', { state: 'stale' })));
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2', { state: 'stale' })));
    await act(async () => {});
    expect(previewed).toEqual([]);
    expect(host.querySelector('[data-testid="review-proposal-remake"]')).not.toBeNull();
  });

  it('keeps another item chosen meanwhile', async () => {
    const using = await accept('P1', holding(one('P1'), one('P2'), one('P3')));
    act(() => row('P3').click());
    await act(async () => {});
    show({ actions: using }, holding(one('P1', { status: accepted }), one('P2'), one('P3')));
    await act(async () => {});
    expect(heading()?.textContent).toContain('P3');
  });

  it('opens nothing once the accept is undone or the case edited, or another proposal opened', async () => {
    const after = holding(one('P1', { status: accepted }), one('P2'));
    let using = await accept('P1', holding(one('P1'), one('P2')));
    show({ actions: using, caseRevision: 3 }, after);
    await act(async () => {});
    expect(previewed).toEqual([]);
    using = await accept('P2', holding(one('P1'), one('P2')));
    show({ actions: using, caseRevision: 2 }, { ...holding(one('P1'), one('P2', { status: accepted }), one('P9')), open: 'P9' } as unknown as Review);
    await act(async () => {});
    expect(previewed).toEqual([]);
    expect(heading()?.textContent).toContain('P9');
  });

  it('is asked by Ctrl+Enter once the proposal is on the screen, and not from another action’s button', async () => {
    asked = [];
    previewed = [];
    show({ actions: accepting('made') }, holding(one('P1'), one('P2')));
    act(() => row('P1').click());
    await act(async () => {});
    const press = (target: Element) => act(async () => void target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true, cancelable: true })));
    await press(host.querySelector('[data-testid="review-proposal-accept"]')!);
    expect(asked).toEqual([]);
    // Nor while it is asked whether to remove it.
    act(() => host.querySelector<HTMLElement>('[data-testid="review-proposal-more"]')!.click());
    await act(async () => {});
    act(() => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].at(-1)!.click());
    expect(host.querySelector('[data-testid="review-proposal-remove-confirm"]')).not.toBeNull();
    await press(row('P1'));
    expect(asked).toEqual([]);
    act(() => host.querySelector<HTMLElement>('.af-review-asks button')!.click());
    const pane = () => host.querySelector<HTMLElement>('[data-pane]')!.dataset.pane;
    for (const each of ['list', 'detail']) (host.querySelector(`.af-glossary-${each}`) as HTMLElement).checkVisibility = () => pane() === each;
    await press(row('P1'));
    expect(asked).toEqual([]);
    expect(pane()).toBe('detail');
    await press(heading()!);
    expect(asked).toEqual(['P1']);
  });

  it('Reject and open next does the same, and asks first where others are built on it', async () => {
    const rejected: string[] = [];
    previewed = [];
    const base = accepting('made');
    const using = { ...base, proposals: { ...base.proposals, rejectNow: async (id: string) => (rejected.push(id), { kind: 'proposalRejected' as const, ids: [id] }) } };
    const none = { builtOnIt: [] };
    show({ actions: using }, holding(one('P1', { builtOnIt: ['P3'] }), one('P2', none), one('P3', { ...none, after: 'P1' })));
    act(() => row('P1').click());
    await act(async () => {});
    const next = () => host.querySelector<HTMLElement>('[data-testid="review-proposal-reject-next"]');
    expect(next()).toBeNull();
    expect(host.querySelector('[data-testid="review-proposal-reject"]')).not.toBeNull();
    act(() => row('P2').click());
    await act(async () => {});
    // Reject…, which asks why, is under More.
    expect(host.querySelector('[data-testid="review-proposal-reject"]')).toBeNull();
    previewed = [];
    act(() => next()!.click());
    await act(async () => {});
    // Others may still wait after an accept before it: the next is made again first here too (#1926).
    const after = (more: Partial<ReviewProposal>) =>
      holding(one('P1', { builtOnIt: ['P3'], ...more }), one('P2', { ...none, status: { status: 'rejected', by: null, at: 1, note: null } }), one('P3', { ...none, after: 'P1', checking: true }));
    show({ actions: using }, after({ checking: true }));
    await act(async () => {});
    expect(settled).toEqual(['P1']);
    expect(previewed).toEqual([]);
    show({ actions: using }, after({}));
    await act(async () => {});
    expect(rejected).toEqual(['P2']);
    expect(previewed).toEqual(['P1']);
    expect(document.activeElement).toBe(heading());
  });

  it('the last is accepted by the first button and its keys too, with no question, and stays chosen (#1948, #1949)', async () => {
    asked = [];
    previewed = [];
    const using = accepting('made');
    show({ actions: using }, holding(one('P1')));
    act(() => row('P1').click());
    await act(async () => {});
    const first = () => host.querySelector<HTMLElement>('[data-testid="review-actions"] button')!;
    expect(button()).toBeNull();
    expect(first().dataset.testid).toBe('review-proposal-accept');
    expect(first().textContent).toBe('Accept');
    expect(first().getAttribute('aria-keyshortcuts')).toMatch(/Enter/);
    previewed = [];
    act(() => {
      first().click();
      first().click();
    });
    await act(async () => {});
    expect(asked).toEqual(['P1']);
    expect(document.querySelector('[role="dialog"]')).toBeNull();
    expect(host.querySelector('[data-testid="review-proposal-all-decided"]')).toBeNull();
    show({ actions: using }, holding(one('P1', { status: accepted })));
    await act(async () => {});
    expect(previewed).toEqual([]);
    expect(heading()?.textContent).toContain('P1');
    expect(document.activeElement).toBe(heading());
    expect(host.querySelector('[data-testid="review-proposal-all-decided"]')).not.toBeNull();
    show({ actions: using }, holding(one('P2')));
    act(() => row('P2').click());
    await act(async () => {});
    await act(async () => void row('P2').dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true, cancelable: true })));
    expect(asked).toEqual(['P1', 'P2']);
  });

  it('is offered only while another can be accepted after it', async () => {
    asked = [];
    previewed = [];
    show({ actions: accepting('made') }, holding(one('P1'), one('P2', { after: 'P9' })));
    act(() => row('P1').click());
    await act(async () => {});
    expect(button()).toBeNull();
    expect(host.querySelector('[data-testid="review-proposal-accept"]')).not.toBeNull();
  });
});

describe('a finding that changed while its form was open (#1800)', () => {
  it('is resolved as the form showed it, and as it is now once that was refused', async () => {
    const of: string[] = [];
    let refused: FindingRefusal | null = { code: 'AF-REVIEW-076', text: 'It has changed.' };
    const resolving: ReviewActions = { ...actions, resolve: async (each) => (of.push(each.problem), refused) };
    const amended = { ...review, findings: [findings[0], { ...findings[1], problem: 'The evidence is of G3.' }] } as Review;
    show({ actions: resolving });
    act(() => findingRow('F2').click());
    act(() => host.querySelector<HTMLElement>('[data-testid="review-resolve-start"]')!.click());
    type('Reworded.');
    show({ actions: resolving }, amended);
    const press = () => act(async () => host.querySelector<HTMLElement>('[data-testid="review-resolve"]')!.click());
    await press();
    expect(of).toEqual(['No evidence for G1']);
    // The form is still there, with why.
    expect(host.querySelector('[role="alert"]')?.textContent).toContain('It has changed.');
    refused = null;
    await press();
    expect(of).toEqual(['No evidence for G1', 'The evidence is of G3.']);
    expect(host.querySelector('[data-testid="review-resolve"]')).toBeNull();
  });

  const press = (id: string) => act(async () => host.querySelector<HTMLElement>(`[data-testid="${id}"]`)!.click());
  const amendedIn = (id: string) => ({ ...review, findings: findings.map((each) => (each.id === id ? { ...each, problem: 'As amended.' } : each)) }) as Review;
  it('is still the one the form showed after a refusal for another reason', async () => {
    const of: string[] = [];
    const resolving: ReviewActions = { ...actions, resolve: async (each) => (of.push(each.problem), { code: 'AF-REVIEW-011', text: 'No answer.' }) };
    show({ actions: resolving });
    act(() => findingRow('F2').click());
    await press('review-resolve-start');
    type('Reworded.');
    show({ actions: resolving }, amendedIn('F2'));
    await press('review-resolve');
    await press('review-resolve');
    expect(of).toEqual(['No evidence for G1', 'No evidence for G1']);
  });

  it.each([false, true])('is recorded in the case as the form showed it, refuted: %s', async (refuted) => {
    const of: unknown[] = [];
    const recording: ReviewActions = { ...actions, recordChallenge: async (each, note, also) => (of.push([each.problem, note, also ?? false]), null) };
    show({ actions: recording });
    act(() => findingRow('F1').click());
    await press('review-resolve-start');
    show({ actions: recording }, amendedIn('F1'));
    act(() => host.querySelector<HTMLElement>(`input[type="radio"][value="${refuted ? 'refuted' : 'recorded'}"]`)!.click());
    type('It holds.');
    if (refuted) act(() => host.querySelector<HTMLElement>('input[data-testid="review-challenge-also-record"]')!.click());
    await press('review-challenge-end');
    expect(of).toEqual([[findings[0].problem, 'It holds.', refuted]]);
  });

  it('is asked nothing of once another review is shown', async () => {
    show({ reviews: 1 });
    act(() => findingRow('F2').click());
    await press('review-resolve-start');
    expect(host.querySelector('[data-testid="review-resolve"]')).not.toBeNull();
    show({ reviews: 2 });
    expect(host.querySelector('[data-testid="review-resolve"]')).toBeNull();
  });

  it('is resolved once, though pressed twice before the answer', async () => {
    let answer: () => void = none;
    let times = 0;
    const resolving: ReviewActions = {
      ...actions,
      resolve: () => {
        times += 1;
        return new Promise((resolve) => (answer = () => resolve(null)));
      },
    };
    show({ actions: resolving });
    act(() => findingRow('F2').click());
    await press('review-resolve-start');
    type('Reworded.');
    await press('review-resolve');
    await press('review-resolve');
    expect(times).toBe(1);
    await act(async () => answer());
    expect(host.querySelector('[data-testid="review-resolve"]')).toBeNull();
  });
});

describe('a checked element’s pass assessed one guideline at a time (#1840)', () => {
  it('counts what is assessed of the element as it is where the core gives no coverage of the pass', () => {
    const one = (guideline: string, state: object) => ({ node: { id: 'id-G1', identifier: 'G1', kind: 'goal' }, pass: 'wording', guideline, code: 'no_finding', by: 'Ana', client: null, at: 1, sccgVersion: '0.15.0', state, profile: 'claim_review' });
    const assessments = [one('CL.1', { state: 'stale', changes: [{ change: 'statement' }] }), one('CL.3', { state: 'current' })];
    show({ passesOf: () => ['wording'] }, { ...review, assessments, coverage: [] } as unknown as Review);
    act(() => [...host.querySelectorAll<HTMLElement>('[role="radio"], input[type="radio"]')].find((each) => (each.closest('label') ?? each).textContent?.startsWith('Checked'))!.click());
    act(() => options()[0]!.click());
    expect(host.querySelector('[data-testid="review-checked"]')?.textContent).toContain('1 of 2 assessed');
  });
});

describe('findings an agent said no longer apply (#1929)', () => {
  const word = (standing: 'current' | 'outOfDate' | 'unknown') => ({ noLongerApplies: { at: 7, by: null, client: 'Claude Code', reason: 'G2 names the test.', against: null, standing } });
  const four = [finding('F1', 'G1', word('current')), finding('F2', 'G2'), finding('F3', 'G2', word('unknown')), finding('F4', 'G1', word('outOfDate'))];
  const holding = (list: ReviewFinding[]) => ({ ...review, findings: list, proposals: [] }) as unknown as Review;
  const done = (each: ReviewFinding) => ({ ...each, status: { status: 'resolved', at: 9, by: null, note: null, outcome: 'noLongerApplies' } }) as ReviewFinding;
  const at = (testId: string) => host.querySelector<HTMLElement>(`[data-testid="${testId}"]`);
  const chosenId = () => host.querySelector('[data-testid="review-finding"] h3')?.textContent?.split(' ')[0];
  const buttons = () => [...at('review-actions')!.querySelectorAll('button')].map((each) => each.textContent);
  const press = (target: Element, more: KeyboardEventInit = {}) => target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true, cancelable: true, ...more }));
  /** The form's submit, as pressing Enter in its field does. */
  const submit = () => act(async () => void host.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true })));

  it('stand in a group of their own after those that need work, each with its count', () => {
    show({}, holding(four));
    const groups = [...host.querySelectorAll<HTMLElement>('[role="listbox"] [role="group"]')];
    const heading = (group: HTMLElement) => document.getElementById(group.getAttribute('aria-labelledby') ?? '')?.textContent;
    expect(groups.map(heading)).toEqual(['Needs work (2)', 'To confirm (2)']);
    expect(groups.map((group) => [...group.querySelectorAll<HTMLElement>('[role="option"]')].map((option) => description(option)?.split(' ')[0]))).toEqual([
      ['F4', 'F2'],
      ['F1', 'F3'],
    ]);
    // The element is on the row, as its heading does not say it.
    expect(description(findingRow('F1'))).toBe('F1 · G1 · CL.1 · said no longer to apply');
    expect(description(findingRow('F4'))).toBe('F4 · G1 · CL.1 · note out of date');
    // Arrows go from the one to the other: one list.
    expect(host.querySelectorAll('[role="listbox"]')).toHaveLength(1);
  });

  it('are confirmed or not in the bar, and one that needs work is given no confirmation', () => {
    show({}, holding(four));
    act(() => findingRow('F1').click());
    expect(buttons()).toEqual(['Confirm and open next', 'Confirm: no longer applies', 'Still applies', 'More']);
    act(() => findingRow('F2').click());
    expect(buttons()).toEqual(['Propose a fix…', 'Resolve…', 'More']);
    act(() => findingRow('F4').click());
    expect(buttons()).toEqual(['Propose a fix…', 'Resolve…', 'Still applies', 'More']);
    // The last to confirm has no next.
    show({}, holding([four[0]!, four[1]!]));
    act(() => findingRow('F1').click());
    expect(buttons()).toEqual(['Confirm: no longer applies', 'Still applies', 'More']);
  });

  it('are confirmed all together only while the list shows two of them, and never one that needs work (#1929)', () => {
    const asked: string[][] = [];
    const all: ReviewActions = { ...actions, confirmAll: (each) => asked.push(each.map((one) => one.id)) };
    show({ actions: all }, holding(four));
    act(() => at('review-confirm-all')!.click());
    expect(asked).toEqual([['F1', 'F3']]);
    show({ actions: all }, holding(four.slice(0, 2)));
    expect(at('review-confirm-all')).toBeNull();
  });

  it('say whether the word is out of date, or that it cannot be told', () => {
    show({}, holding(four));
    const age = (id: string) => {
      act(() => findingRow(id).click());
      return at('review-finding-note-age')?.textContent ?? null;
    };
    expect(age('F1')).toBeNull();
    expect(age('F3')).toBe('Assurance Forge cannot tell whether the element has changed since this was said.');
    expect(age('F4')).toBe('The element has changed since this was said.');
  });

  it('keep the ordinary Resolve under More, which asks how', async () => {
    show({}, holding(four));
    act(() => findingRow('F1').click());
    act(() => at('review-more')!.click());
    await act(async () => {});
    const items = [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')];
    expect(items.map((item) => item.textContent)).toEqual(['Resolve another way…', 'Propose a fix…', 'Edit…', 'Remove…']);
    act(() => items[0]!.click());
    expect(at('review-resolve-note')).not.toBeNull();
  });

  it('open the next to confirm with Ctrl+Enter, once each, down the rows and round to the top', async () => {
    const asked: string[] = [];
    let answer: (refused: null) => void = () => {};
    const confirming: ReviewActions = { ...actions, confirmNoLonger: (each) => (asked.push(each.id), new Promise((resolve) => (answer = resolve))) };
    show({ actions: confirming }, holding(four));
    act(() => findingRow('F3').click());
    act(() => findingRow('F3').focus());
    act(() => void press(findingRow('F3')));
    // Pressed again before it is answered: nothing more is confirmed.
    act(() => void press(findingRow('F3')));
    act(() => at('review-confirm-next')?.click());
    expect(asked).toEqual(['F3']);
    await act(async () => answer(null));
    // Not before the review is read again.
    expect(chosenId()).toBe('F3');
    show({ actions: confirming }, holding([four[0]!, four[1]!, done(four[2]!), four[3]!]));
    await act(async () => {});
    expect(chosenId()).toBe('F1');
    expect(document.activeElement).toBe(host.querySelector('[data-testid="review-finding"] h3'));
    // The last of them: confirmed by the same keys, and nothing is opened.
    act(() => void press(document.activeElement!));
    expect(asked).toEqual(['F3', 'F1']);
    await act(async () => answer(null));
    show({ actions: confirming }, holding([done(four[0]!), four[1]!, done(four[2]!), four[3]!]));
    await act(async () => {});
    expect(chosenId()).toBe('F1');
    expect(at('review-finding-resolved')?.textContent).toContain('Confirmed as no longer applying');
    // With the agent's reason, still said as the agent's.
    expect(at('review-finding-no-longer-applies')?.textContent).toContain('said by the agent Claude Code');
  });

  it('leave one that needs work alone at Ctrl+Enter', () => {
    const asked: string[] = [];
    show({ actions: { ...actions, confirmNoLonger: async (each) => (asked.push(each.id), null) } }, holding(four));
    act(() => findingRow('F4').click());
    act(() => void press(findingRow('F4')));
    expect(asked).toEqual([]);
  });

  it('stay chosen, saying why, when the confirmation is refused, and the next can be asked for again', async () => {
    const refused: FindingRefusal = { code: 'AF-REVIEW-079', text: 'Changed since.' };
    show({ actions: { ...actions, confirmNoLonger: async () => refused } }, holding(four));
    act(() => findingRow('F1').click());
    await act(async () => at('review-confirm-next')!.click());
    expect(chosenId()).toBe('F1');
    expect(host.querySelector('[role="alert"]')?.textContent).toBe('Changed since.');
    expect(at('review-confirm-next')!.getAttribute('aria-disabled')).not.toBe('true');
  });

  it('are shown again where the tab is when a decision is taken back', () => {
    show({}, holding(four));
    act(() => findingRow('F2').click());
    show({ reveal: { kind: 'finding', id: 'F1', inPlace: true } }, holding(four));
    expect(chosenId()).toBe('F1');
    expect(host.querySelector<HTMLElement>('[data-pane]')!.dataset.pane).toBe('list');
  });

  it('or any other are resolved only once how is written', async () => {
    const resolved: string[] = [];
    show({ actions: { ...actions, resolve: async (each, note) => (resolved.push(`${each.id} ${note}`), null) } }, holding(four));
    act(() => findingRow('F2').click());
    act(() => at('review-resolve-start')!.click());
    const field = at('review-resolve-note') as HTMLInputElement;
    expect(field.getAttribute('aria-required')).toBe('true');
    expect(field.labels?.[0]?.textContent).toBe('How it was resolved (required)');
    expect(field.getAttribute('aria-invalid')).not.toBe('true');
    // Tried without it, from the button: said at the field, which has focus.
    act(() => at('review-resolve')!.focus());
    await submit();
    expect(field.getAttribute('aria-invalid')).toBe('true');
    expect(host.textContent).toContain('Say how it was resolved first.');
    expect(document.activeElement).toBe(field);
    type('  ');
    await submit();
    expect(resolved).toEqual([]);
    type('G2 names the test.');
    expect(field.getAttribute('aria-invalid')).not.toBe('true');
    await submit();
    expect(resolved).toEqual(['F2 G2 names the test.']);
  });

  it('a doubt ended as fixed says how too, and one recorded need not', async () => {
    show({}, holding([finding('F2', 'G2', { doubt: 'undermining' })]));
    act(() => findingRow('F2').click());
    act(() => at('review-resolve-start')!.click());
    await submit();
    expect(at('review-resolve-note')!.getAttribute('aria-invalid')).toBe('true');
    expect(host.textContent).toContain('Say how it was resolved first.');
    act(() => host.querySelector<HTMLElement>('input[value="recorded"]')!.click());
    expect(at('review-resolve-note')!.getAttribute('aria-required')).toBeNull();
    expect(at('review-resolve-note')!.getAttribute('aria-invalid')).not.toBe('true');
    act(() => host.querySelector<HTMLElement>('input[value="refuted"]')!.click());
    await submit();
    expect(host.textContent).toContain('Say why it does not hold first.');
  });

  it('are confirmed by Ctrl+Enter neither while something is asked nor from another action’s button', async () => {
    const asked: string[] = [];
    show({ actions: { ...actions, confirmNoLonger: async (each) => (asked.push(`gone ${each.id}`), null), confirm: async (each) => (asked.push(`still ${each.id}`), null) } }, holding(four));
    act(() => findingRow('F1').click());
    act(() => at('review-confirm')!.focus());
    act(() => void press(at('review-confirm')!));
    expect(asked).toEqual([]);
    act(() => at('review-more')!.click());
    await act(async () => {});
    act(() => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')][3]!.click());
    const remove = at('review-remove-confirm')!;
    act(() => remove.focus());
    act(() => void press(remove));
    act(() => void press(findingRow('F1')));
    act(() => at('review-confirm-next')!.click());
    await act(async () => at('review-confirm')!.click());
    expect(asked).toEqual([]);
    for (const id of ['review-confirm-next', 'review-confirm-gone', 'review-confirm']) {
      expect(at(id)!.getAttribute('aria-disabled')).toBe('true');
      expect(at(id)!.className).not.toContain('primary');
      expect(document.getElementById(at(id)!.getAttribute('aria-describedby') ?? '')?.textContent).toBe('Finish or cancel what is asked first.');
    }
  });

  it('are not confirmed by Ctrl+Enter on a link or button of the detail', async () => {
    const asked: string[] = [];
    show({ actions: { ...actions, confirmNoLonger: async (each) => (asked.push(each.id), null) } }, holding(four));
    act(() => findingRow('F1').click());
    const detail = host.querySelector('[data-testid="review-finding"]')!;
    const others = [...detail.querySelectorAll<HTMLElement>('button, a')].filter((each) => !each.dataset.testid?.startsWith('review-confirm'));
    expect(others.map((each) => each.dataset.testid)).toContain('review-finding-node');
    for (const each of others) await act(async () => void press(each));
    expect(asked).toEqual([]);
    await act(async () => void press(detail.querySelector('h3')!));
    expect(asked).toEqual(['F1']);
  });

  it('are read before they are confirmed: where only the list is shown, the keys open the detail first', async () => {
    const asked: string[] = [];
    show({ actions: { ...actions, confirmNoLonger: async (each) => (asked.push(each.id), null) } }, holding(four));
    act(() => findingRow('F1').click());
    const pane = () => host.querySelector<HTMLElement>('[data-pane]')!.dataset.pane;
    for (const each of ['list', 'detail']) (host.querySelector(`.af-glossary-${each}`) as HTMLElement).checkVisibility = () => pane() === each;
    act(() => void press(findingRow('F1')));
    expect(asked).toEqual([]);
    expect(pane()).toBe('detail');
    await act(async () => void press(host.querySelector('[data-testid="review-finding"] h3')!));
    expect(asked).toEqual(['F1']);
  });

  it('leave focus on the heading once the last is confirmed, and a double click opens none again', async () => {
    const asked: string[] = [];
    const one: ReviewActions = { ...actions, confirmNoLonger: async (each) => (asked.push(`gone ${each.id}`), null), reopen: async (id) => (asked.push(`reopen ${id}`), null) };
    show({ actions: one }, holding([four[0]!, four[1]!]));
    act(() => findingRow('F1').click());
    act(() => at('review-confirm-gone')!.focus());
    await act(async () => at('review-confirm-gone')!.click());
    show({ actions: one }, holding([done(four[0]!), four[1]!]));
    expect(document.activeElement).toBe(host.querySelector('[data-testid="review-finding"] h3'));
    await act(async () => void at('review-reopen')!.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 2 })));
    expect(asked).toEqual(['gone F1']);
    await act(async () => void at('review-reopen')!.dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1 })));
    expect(asked).toEqual(['gone F1', 'reopen F1']);
  });

  it('can be confirmed again at once where Undo came before the review was read', async () => {
    show({}, holding(four));
    act(() => findingRow('F1').click());
    await act(async () => at('review-confirm-next')!.click());
    // Read once more, as changed twice: confirmed, and taken back.
    show({}, { ...holding(four), revision: 3 });
    await act(async () => {});
    expect(chosenId()).toBe('F1');
    expect(at('review-confirm-next')!.getAttribute('aria-disabled')).not.toBe('true');
  });

  it('open the next when one is said to still apply, and not where it needs work', async () => {
    show({}, holding(four));
    act(() => findingRow('F1').click());
    await act(async () => at('review-confirm')!.click());
    show({}, holding([{ ...four[0]!, noLongerApplies: null }, ...four.slice(1)]));
    await act(async () => {});
    expect(chosenId()).toBe('F3');
    act(() => findingRow('F4').click());
    await act(async () => at('review-confirm')!.click());
    show({}, holding([four[0]!, four[1]!, four[2]!, { ...four[3]!, noLongerApplies: null }]));
    await act(async () => {});
    expect(chosenId()).toBe('F4');
  });

  it('are heard with the problem and the reason at their heading, and only while they are to be confirmed', () => {
    show({}, holding(four));
    const heard = (id: string) => {
      act(() => findingRow(id).click());
      const of = host.querySelector('[data-testid="review-finding"] h3')!.getAttribute('aria-describedby');
      return of === null ? null : of.split(' ').map((each) => document.getElementById(each)?.textContent);
    };
    expect(heard('F1')).toEqual(['Vague.', four[0]!.noLongerApplies!.reason]);
    expect(heard('F2')).toBeNull();
    expect(heard('F4')).toBeNull();
  });

  it('are not said to have changed since they were filed until they are done, nor their statement the agent’s', () => {
    const changed = { ...four[0]!, state: { state: 'stale', changes: [{ change: 'statement' }] } } as ReviewFinding;
    show({}, holding([changed]));
    expect(description(findingRow('F1'))).toContain('said no longer to apply');
    expect(description(findingRow('F1'))).not.toContain('changed');
    act(() => findingRow('F1').click());
    expect(at('review-finding-statement')!.parentElement!.textContent).toBe('Statement now: The brake is safe.');
  });

  it('keep the reason once confirmed, of a challenge too, told from one fixed, with that it is out of date', () => {
    const word = { ...four[0]!.noLongerApplies!, standing: 'outOfDate' as const };
    const ended = (id: string, confirmed?: true) =>
      finding(id, 'G1', { doubt: 'undermining', noLongerApplies: word, status: { status: 'resolved', at: 9, by: 'Ada', note: null, outcome: 'fixed', ...(confirmed && { confirmed }) } as ReviewFinding['status'] });
    show({ reveal: { kind: 'finding', id: 'F1' } }, holding([ended('F1', true), ended('F2')]));
    expect(description(findingRow('F1'))).toContain('fixed · confirmed as no longer applying');
    expect(at('review-finding-resolved')!.textContent).toContain('Confirmed as no longer applying by Ada');
    expect(at('review-finding-no-longer-reason')!.textContent).toBe(word.reason);
    expect(at('review-finding-note-age')!.textContent).toBe('The element has changed since this was said.');
    act(() => findingRow('F2').click());
    expect(description(findingRow('F2'))).not.toContain('confirmed');
    expect(at('review-finding-no-longer-reason')).toBeNull();
  });

  it('are a group of their own under Challenges with what is done', async () => {
    const doubts = four.map((each) => ({ ...each, doubt: 'undermining' as const }));
    show({ reveal: { kind: 'finding', id: 'F9', filter: 'challenges' } }, holding([...doubts, finding('F9', 'G1', { doubt: 'undermining', status: { status: 'resolved', at: 9, by: null, note: 'So.', outcome: 'fixed' } })]));
    await act(async () => {});
    expect([...host.querySelectorAll('.af-review-group-heading')].map((each) => each.textContent)).toEqual(['Needs work (2)', 'To confirm (2)', 'Fixed 1', 'Refuted 0', 'Recorded 0']);
  });

  it('are exported in the order the groups show', () => {
    let written: string[] = [];
    show({ actions: { ...actions, exportFindings: (each) => (written = each.map((one) => one.id)) } }, holding(four));
    const order = [...host.querySelectorAll<HTMLElement>('[data-row-key]')].map((each) => each.dataset.rowKey!.replace('finding:', ''));
    act(() => at('review-export')!.click());
    act(() => document.querySelector<HTMLElement>('[role="menuitem"]')!.click());
    expect(written).toEqual(order);
  });
});
