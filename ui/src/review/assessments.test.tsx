// @vitest-environment happy-dom
//
// A pass's guidelines assessed one by one (#1397, L6c): a guideline that
// could not be judged is never said as nothing found, a request does not
// finish on one guideline of a pass, and Remove hands the focus on.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { AssessmentCode, Review, ReviewAssessment, ReviewFinding, ReviewMark } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementPass } from '../properties/ElementProperties';
import { notJudgedIn, passStanding, standingText, stoppedText } from './assessments';
import { reviewMarkdown } from './reviewMarkdown';
import { nodeChecks, requestProgress } from './reviewRequest';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const node = { id: 'n1', identifier: 'G3', kind: 'goal' };
const current = { state: 'current' };
const stale = { state: 'stale', changes: [{ change: 'statement' }] };
const ids = ['CL.1', 'CL.2', 'CL.3'];
const packages = [{ id: 'EVIDENCE_ITEM', displayName: 'Evidence item' }];

const assessed = (guideline: string, code: AssessmentCode, more: object = {}) =>
  ({ node, pass: 'wording', guideline, code, package: code === 'cannot_judge' ? 'EVIDENCE_ITEM' : null, packageState: code === 'cannot_judge' ? 'partial' : null, reason: null, by: null, client: 'Claude Code', at: 10, sccgVersion: '0.12.2', state: current, profile: 'claim_review', ...more }) as unknown as ReviewAssessment;
const mark = (state: object = current) => ({ node, pass: 'wording', by: null, client: null, at: 10, sccgVersion: '0.12.2', state, profile: 'claim_review' }) as unknown as ReviewMark;
const finding = (guideline: string) =>
  ({ id: 'F1', node, pass: 'wording', guidelines: [guideline], filedAt: 10, status: { status: 'open' }, state: current, profile: 'claim_review' }) as unknown as ReviewFinding;
const says = (findings: ReviewFinding[], marks: ReviewMark[], assessments: ReviewAssessment[]) => standingText(passStanding('wording', findings, marks, assessments, ids), t);

describe('where a pass stands', () => {
  it('never says nothing found of a guideline that could not be judged', () => {
    expect(says([], [mark()], [assessed('CL.2', 'cannot_judge')])).toBe('1 could not be judged · nothing else found');
    expect(says([], [], [assessed('CL.1', 'no_finding'), assessed('CL.2', 'cannot_judge'), assessed('CL.3', 'not_applicable')])).toMatch(/^1 could not be judged · nothing else found · /);
    expect(says([], [], ids.map((id) => assessed(id, 'cannot_judge')))).toMatch(/^3 could not be judged · (?!nothing)/);
    expect(says([finding('CL.1')], [], [assessed('CL.2', 'cannot_judge'), assessed('CL.3', 'no_finding')])).toBe('1 open finding · 1 could not be judged');
  });

  it('says how much is assessed until all of it is, and nothing found once it is clean', () => {
    expect(says([], [], [assessed('CL.1', 'no_finding', { client: null })])).toBe('1 of 3 assessed');
    expect(says([], [], ids.map((id) => assessed(id, 'no_finding', { client: null })))).toBe('Nothing found');
    // A finding alone reads as it always has.
    expect(says([finding('CL.1')], [], [])).toBe('1 open finding');
  });

  it('gives the assessment of a changed element no weight, and an open finding stands for its guideline', () => {
    expect(says([], [], [assessed('CL.2', 'cannot_judge', { state: stale })])).toBe('Assessed before the element changed');
    expect(says([], [mark(stale)], [assessed('CL.1', 'no_finding', { client: null })])).toBe('1 of 3 assessed');
    expect(notJudgedIn('wording', [finding('CL.2')], [assessed('CL.2', 'cannot_judge')])).toEqual([]);
    expect(stoppedText(assessed('CL.2', 'cannot_judge'), packages, t)).toBe('Evidence item: incomplete');
  });
});

const review = (assessments: ReviewAssessment[], more: object = {}) =>
  ({
    revision: 1,
    sccgVersion: '0.12.2',
    findings: [],
    marks: [],
    proposals: [],
    requests: [],
    requestNodes: [{ id: 'n1', profile: 'claim_review', passes: ['wording'] }],
    assessments,
    coverage: [{ node: 'n1', profile: 'claim_review', passes: [{ pass: 'wording', guidelines: ids.map((guideline) => ({ guideline, assessed: assessments.find((each) => each.guideline === guideline)?.code ?? null })), completed: false, clean: false }], differentData: false }],
    ...more,
  }) as unknown as Review;

describe('a node assessed one guideline at a time', () => {
  it('is checked once each guideline is assessed, not at the first', () => {
    const ask = { nodes: ['n1'], at: 0 };
    const part = review([assessed('CL.1', 'no_finding')]);
    expect(nodeChecks(part, () => ['wording']).get('n1')?.check).toBe('being');
    expect(requestProgress(ask, part).done).toBe(false);
    const whole = requestProgress(ask, review([assessed('CL.1', 'no_finding'), assessed('CL.2', 'cannot_judge'), assessed('CL.3', 'no_finding')]));
    expect(whole).toMatchObject({ done: true, notJudged: 1 });
  });

  it('is checked with an open challenge on the one guideline left, which it keeps from being assessed', () => {
    const doubt = { ...finding('CL.3'), doubt: 'rebutting', filedAt: -5 } as unknown as ReviewFinding;
    const these = [assessed('CL.1', 'no_finding'), assessed('CL.2', 'no_finding')];
    expect(nodeChecks(review(these, { findings: [doubt] }), () => ['wording']).get('n1')?.check).toBe('checked');
    expect(nodeChecks(review(these, { findings: [{ ...doubt, status: { status: 'resolved', at: 1 } }], requests: [{ id: 'R1', nodes: ['n1'], at: 0, status: { status: 'active' } }] }), () => ['wording']).get('n1')?.check).toBe('being');
  });

  it('is exported by what is assessed of it now, not by the mark of it as it was', () => {
    const text = reviewMarkdown({
      caseName: 'Case',
      review: review(ids.map((id) => assessed(id, 'no_finding')), { marks: [mark(stale)] }),
      order: ['n1'],
      nodeText: () => null,
      guidelineTitle: () => 'Title',
      passName: (_: string | null, pass: string | null) => pass ?? 'all',
      packages,
      termName: () => null,
      time: String,
      t,
    } as unknown as Parameters<typeof reviewMarkdown>[0]);
    expect(text).toContain('Assessed 3 of 3: wording');
    expect(text).not.toContain('Nothing found');
  });

  it('is exported with what could not be judged, and no pass of it as nothing found', () => {
    const text = reviewMarkdown({
      caseName: 'Case',
      review: review([assessed('CL.2', 'cannot_judge', { reason: 'Cut short.' })], { marks: [mark()] }),
      order: ['n1'],
      nodeText: () => null,
      guidelineTitle: () => 'Title',
      passName: (_: string | null, pass: string | null) => pass ?? 'all',
      packages,
      termName: () => null,
      time: String,
      t,
    } as unknown as Parameters<typeof reviewMarkdown>[0]);
    expect(text).toContain('**Could not be judged**: CL.2 Title (wording');
    expect(text).toContain('  - Evidence item: incomplete\n  - Reason: Cut short.');
    expect(text).toContain('Nothing else found: wording');
    expect(text).not.toContain('Nothing found: wording');
  });

  describe('exported once the element changed (#1840)', () => {
    const exported = (these: ReviewAssessment[], more: object = {}) =>
      reviewMarkdown({
        caseName: 'Case',
        review: review(these, more),
        order: ['n1'],
        nodeText: () => null,
        guidelineTitle: () => 'Title',
        passName: (_: string | null, pass: string | null) => pass ?? 'all',
        packages,
        termName: () => null,
        time: String,
        t,
      } as unknown as Parameters<typeof reviewMarkdown>[0]);

    it('counts only what could not be judged of it as it is, and lists the rest as changed since', () => {
      const was = assessed('CL.2', 'cannot_judge', { state: stale });
      const text = exported([was]);
      expect(text).not.toContain('Guidelines that could not be judged');
      expect(text).toMatch(/\*\*Could not be judged\*\*: CL\.2 Title .*\(changed since\)/);
      expect(exported([was, assessed('CL.1', 'cannot_judge')])).toContain('Guidelines that could not be judged: 1, on elements: 1');
    });

    it('counts none of it as assessed, with the coverage of its pass or without', () => {
      const these = [assessed('CL.1', 'no_finding', { state: stale }), assessed('CL.2', 'no_finding')];
      expect(exported(these, { coverage: [] })).toContain('Assessed 1 of 2: wording (changed since)');
      const guidelines = ids.map((guideline) => ({ guideline, assessed: guideline === 'CL.2' ? 'no_finding' : null }));
      const coverage = [{ node: 'n1', profile: 'claim_review', differentData: false, passes: [{ pass: 'wording', guidelines, completed: false, clean: false }] }];
      expect(exported(these, { coverage })).toContain('Assessed 1 of 3: wording (changed since)');
      expect(exported([these[1]], { coverage })).toMatch(/Assessed 1 of 3: wording$/m);
    });

    it('says nothing found of a pass marked now, whatever could not be judged of the element as it was', () => {
      const was = [assessed('CL.2', 'cannot_judge', { state: stale })];
      expect(exported(was, { marks: [mark()] })).toContain('Nothing found: wording');
      expect(exported(was, { marks: [mark(stale)] })).toContain('Nothing else found: wording (changed since)');
    });
  });
});

describe('Remove', () => {
  let host: HTMLElement;
  let root: Root;
  beforeEach(() => {
    host = document.createElement('div');
    document.body.append(host);
    root = createRoot(host);
  });
  afterEach(() => {
    act(() => root.unmount());
    host.remove();
  });
  const show = (items: ReviewAssessment[], marks: ReviewMark[], onUnassess: (id: string) => Promise<string | null>) =>
    act(() =>
      root.render(
        <ul>
          <ElementPass
            pass={{ id: 'wording', name: 'Wording', question: '' }}
            standing={passStanding('wording', [], marks, items, ids)}
            t={t}
            onMark={() => Promise.resolve(null)}
            notJudged={notJudgedIn('wording', [], items)}
            packages={packages}
            onUnassess={onUnassess}
          />
        </ul>,
      ),
    );
  const removes = () => [...host.querySelectorAll<HTMLButtonElement>('[data-assessment-remove]')];

  it('hands the focus to the next, then the one before, then the pass', async () => {
    let items = ids.map((id) => assessed(id, 'cannot_judge'));
    const taken: string[] = [];
    const remove = (id: string) => {
      taken.push(id);
      items = items.filter((each) => each.guideline !== id);
      show(items, [], remove);
      return Promise.resolve(null);
    };
    show(items, [], remove);
    const press = async (at: number) => {
      const button = removes()[at];
      button.focus();
      await act(async () => button.click());
      return document.activeElement?.getAttribute('aria-label') ?? '';
    };
    expect(await press(1)).toContain('CL.3');
    expect(await press(1)).toContain('CL.1');
    expect(await press(0)).toBe('Mark nothing found: Wording');
    expect(taken).toEqual(['CL.2', 'CL.3', 'CL.1']);
  });

  it('keeps the focus in the row when an agent’s filing takes the focused Remove away', () => {
    show([assessed('CL.1', 'cannot_judge'), assessed('CL.2', 'cannot_judge')], [], () => Promise.resolve(null));
    act(() => removes()[0].focus());
    show([assessed('CL.2', 'cannot_judge')], [], () => Promise.resolve(null));
    expect(document.activeElement?.getAttribute('aria-label')).toContain('CL.2');
  });

  it('can be removed under a mark when it is of the element as it was', () => {
    show([assessed('CL.2', 'cannot_judge', { state: stale })], [mark()], () => Promise.resolve(null));
    expect(removes()[0].getAttribute('aria-disabled')).not.toBe('true');
  });

  it('is held while the pass is marked, as the mark would then say nothing found', async () => {
    const taken: string[] = [];
    show([assessed('CL.2', 'cannot_judge')], [mark()], (id) => {
      taken.push(id);
      return Promise.resolve(null);
    });
    await act(async () => removes()[0].click());
    expect(taken).toEqual([]);
    expect(host.textContent).toContain('Remove the pass’s mark first.');
  });
});
