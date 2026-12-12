// @vitest-environment happy-dom
//
// The Review tab's findings (#1031): each row two lines, the problem's first
// sentence and the marks; in the By-element order, rows under their
// element's heading; and the detail in the decided order. The browser checks
// are in e2e/findings-list.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Review, ReviewFinding, ReviewProposal } from './core/Core';
import { translate, type MessageKey } from './i18n/messages';
import { findingMarks, ReviewPanel, type ReviewActions } from './ReviewPanel';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const none = () => {};
const answered = async () => null;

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
    noLongerApplies: { at: 1, by: null, client: 'Claude Code', reason: 'Fixed.' },
    amended: [{ at: 1, client: 'Claude Code', guidelines: ['CL.1'], problem: 'Cites a plan.', repair: null }],
  }),
];

const proposal = { id: 'P1', answers: 'F3', status: { status: 'open' }, state: 'current', changes: [], chain: ['P1'], after: null, client: null, by: null, pattern: null, checking: false, why: null } as unknown as ReviewProposal;

const review = { revision: 1, sccgVersion: '0.11.0', findings, proposals: [proposal], open: null, marks: [], requests: [], requestNodes: [], nextRequest: 'R1' } as unknown as Review;

const actions: ReviewActions = {
  edit: () => null,
  resolve: answered,
  resolveChallenge: answered,
  recordChallenge: answered,
  reopen: answered,
  confirm: answered,
  remove: answered,
  openGuideline: none,
  propose: none,
  proposals: { preview: async () => {}, accept: none, reject: none, acceptChain: none, remake: answered, remove: answered, openPattern: none, setWhy: answered },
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
      passesOf={() => []}
      selected={null}
      onShow={(node) => shown.push(node)}
      reviewer={null}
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
const label = (option: HTMLElement) => option.querySelector('.datum-list-item-label')?.textContent ?? '';
const description = (option: HTMLElement) => document.getElementById(option.getAttribute('aria-describedby') ?? '')?.textContent ?? null;
const findingRow = (id: string) => options().find((option) => description(option)?.startsWith(`${id} `))!;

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
    expect(description(row)).toBe('F1 · EV.4, CL.3 · undermining');
    expect(row.textContent).not.toContain('Claude Code');
    // The description describes the row; the summary names it.
    expect(row.getAttribute('aria-labelledby')).not.toContain(row.getAttribute('aria-describedby'));
    expect(label(findingRow('F2'))).toBe('No evidence for G1');
    expect(description(findingRow('F3'))).toBe('F3 · CL.1 · amended · element changed since · said no longer to apply');
    // In another order, it is.
    expect(findingMarks(findings[0]!, t, true)).toBe('F1 · G2 · EV.4, CL.3 · undermining · new');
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
    const notices = host.querySelector('[data-section="notices"]')!;
    const noticeIds = [...notices.querySelectorAll<HTMLElement>('[data-testid]')].map((each) => each.dataset.testid).filter((each) => each !== 'review-finding-no-longer-reason');
    expect(noticeIds.indexOf('review-finding-no-longer-applies')).toBeLessThan(noticeIds.indexOf('review-finding-stale'));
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
  it('chooses the row now in its place once the review it changed is drawn, so it previews nothing while that is checked', async () => {
    const waiting = (id: string) => ({ ...proposal, id, answers: null, chain: [id], renamed: [], added: [] }) as unknown as ReviewProposal;
    const before = { ...review, findings: [], proposals: [waiting('P1'), waiting('P2')] } as unknown as Review;
    const after = { ...before, proposals: [waiting('P1')] } as unknown as Review;
    const previewed: Array<string | null> = [];
    const removing: ReviewActions = {
      ...actions,
      proposals: {
        ...actions.proposals,
        preview: async (id) => void previewed.push(id),
        // As the page does: the review is read again, and drawn, after the answer.
        remove: async () => {
          // The core answers later, not in the click.
          await new Promise((resolve) => setTimeout(resolve, 0));
          root.render(panel({ actions: removing, freshness: 'checking' }, after));
          return null;
        },
      },
    };
    show({ actions: removing }, before);
    const row = (id: string) => options().find((option) => label(option).startsWith(`${id} `))!;
    act(() => row('P2').click());
    await act(async () => {});
    previewed.length = 0;
    act(() => host.querySelector<HTMLElement>('[data-testid="review-proposal-more"]')!.click());
    await act(async () => {});
    act(() => [...document.querySelectorAll<HTMLElement>('[role="menuitem"]')].find((each) => each.textContent?.includes('Remove'))!.click());
    // Outside act, as in the page: the review's new render comes after the action's answer.
    const environment = globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean };
    environment.IS_REACT_ACT_ENVIRONMENT = false;
    try {
      host.querySelector<HTMLElement>('[data-testid="review-proposal-remove-confirm"]')!.click();
      await new Promise((resolve) => setTimeout(resolve, 50));
    } finally {
      environment.IS_REACT_ACT_ENVIRONMENT = true;
    }
    await act(async () => {});
    expect(row('P1').getAttribute('aria-selected')).toBe('true');
    // Chosen on the review as it is now: being checked, it previews nothing.
    expect(previewed).not.toContain('P1');
  });
});
