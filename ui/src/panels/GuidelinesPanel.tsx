// The Guidelines tab of the bottom dock (milestone 3, step 5, G2; SG4, SG8,
// SG9): the SCCG catalogue built in, by category or by the element role it
// reviews, with the chosen guideline whole beside the list. The catalogue's
// text is shown as published, in English (SG8); the tab's own words are
// translated. Its attribution is the footer (SG9). The list and the detail
// are side by side; in a narrow dock, one at a time, as the Glossary's.

import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import type { Guideline, Guidelines } from '../core/Core';
import { Button, ChevronLeft, ExternalLink, ReferenceLink, SegmentedControl, Tree, type TreeNode } from '../design';
import { codeList } from '../shared/codeList';
import type { Language, MessageKey } from '../i18n/messages';
import type { AddressOpener } from '../shared/openAddress';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How the list is ordered (SG4). */
export type GuidelinesOrder = 'category' | 'role';

/** A row: a category or a role, or a guideline under one, by its place in the tree. */
type Row = `c:${string}` | `r:${string}` | `g:${string}:${string}`;

/** SCCG's element roles, in the catalogue's order of profiles. */
const ROLES: readonly string[] = ['claim', 'strategy', 'evidence', 'context', 'assumption', 'justification', 'challenge'];

const ROLE_WORDS: Record<string, MessageKey> = {
  claim: 'sccgRoleClaim',
  strategy: 'sccgRoleStrategy',
  evidence: 'sccgRoleEvidence',
  context: 'sccgRoleContext',
  assumption: 'sccgRoleAssumption',
  justification: 'sccgRoleJustification',
  challenge: 'sccgRoleChallenge',
};

/** A role in the interface language, or as the catalogue writes it when it is one this does not know. */
export function roleText(role: string, t: T): string {
  const key = ROLE_WORDS[role];
  return key ? t(key) : role;
}

/** The tree of `guidelines` in `order`: each guideline once under its category, or under each role whose profile holds it. */
export function guidelineTree(guidelines: Guidelines, order: GuidelinesOrder, t: T): TreeNode<Row>[] {
  const leaf = (group: string, guideline: Guideline): TreeNode<Row> => ({
    value: `g:${group}:${guideline.id}`,
    label: (
      <>
        <span className="datum-mono">{guideline.id}</span> {guideline.title}
      </>
    ),
    textValue: `${guideline.id} ${guideline.title}`,
  });
  if (order === 'category') {
    return guidelines.categories.map((category) => {
      const held = guidelines.guidelines.filter((guideline) => guideline.category === category.id);
      return { value: `c:${category.id}`, label: category.title, meta: String(held.length), children: held.map((guideline) => leaf(category.id, guideline)) };
    });
  }
  return ROLES.filter((role) => guidelines.profiles.some((profile) => profile.roles.includes(role))).map((role) => {
    const profile = guidelines.profiles.find((each) => each.roles.includes(role));
    const held = (profile?.guidelineIds ?? []).flatMap((id) => guidelines.guidelines.filter((guideline) => guideline.id === id));
    return { value: `r:${role}`, label: roleText(role, t), meta: String(held.length), children: held.map((guideline) => leaf(role, guideline)) };
  });
}

/** The guideline id of a row, or null for a group. */
function guidelineOf(row: Row | null): string | null {
  if (!row?.startsWith('g:')) return null;
  return row.slice(row.indexOf(':', 2) + 1);
}

/** The row showing `id` in `tree`: `preferred` when it is in `tree` and shows it, else its first. */
function rowOf(tree: TreeNode<Row>[], id: string | null, preferred: Row | null): Row | null {
  const rows = new Set<Row>(tree.flatMap((group) => [group.value, ...(group.children ?? []).map((child) => child.value)]));
  const kept = preferred !== null && rows.has(preferred) ? preferred : null;
  if (id === null) return kept;
  if (guidelineOf(kept) === id) return kept;
  for (const group of tree) {
    const found = group.children?.find((child) => guidelineOf(child.value) === id);
    if (found) return found.value;
  }
  return null;
}

/**
 * A guideline to open, from another panel: shown, its group open, its
 * detail in front (SG5); in the role order, under `role` when that role
 * reviews it; the focus on it when asked.
 */
export interface GuidelineReveal {
  id: string;
  role?: string;
  focus?: boolean;
}

export function GuidelinesPanel({
  guidelines,
  language,
  t,
  order,
  onOrder,
  reveal = null,
  onRevealed,
  fileOn = null,
  opener,
}: {
  /** The catalogue; null while it is asked for, `unavailable` when it could not be had. */
  guidelines: Guidelines | null | 'unavailable';
  language: Language;
  t: T;
  order: GuidelinesOrder;
  onOrder: (order: GuidelinesOrder) => void;
  reveal?: GuidelineReveal | null;
  onRevealed?: () => void;
  /** The node selected, when it has a profile: a guideline of it can be filed as a finding on it (FI8). */
  fileOn?: FileOn | null;
  /**
   * Opens the licence, one of the product's own addresses (#1081): through
   * the desktop's shell, or a new tab in the browser.
   */
  opener: AddressOpener;
}) {
  const catalogue = guidelines === 'unavailable' ? null : guidelines;
  // The row chosen: a group, or a guideline under one.
  const [row, setRow] = useState<Row | null>(null);
  const [closed, setClosed] = useState<ReadonlySet<Row>>(new Set());
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  const list = useRef<HTMLDivElement>(null);
  const detail = useRef<HTMLDivElement>(null);
  const tree = useMemo(() => (catalogue ? guidelineTree(catalogue, order, t) : []), [catalogue, order, t]);
  // In the order shown: the row chosen, or its guideline's first row there.
  const shown = rowOf(tree, guidelineOf(row), row);
  const selected = guidelineOf(shown);
  const groupOf = (target: Row | null) => tree.find((group) => group.value === target || group.children?.some((child) => child.value === target))?.value ?? null;
  const openGroup = (target: Row | null) => {
    const group = groupOf(target);
    if (!group) return;
    setClosed((before) => {
      if (!before.has(group)) return before;
      const next = new Set(before);
      next.delete(group);
      return next;
    });
  };
  // The row chosen kept in view, whoever chose it.
  useEffect(() => {
    list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.scrollIntoView?.({ block: 'nearest' });
  }, [shown]);
  // In the other order, the guideline chosen is shown: its group opened.
  // A heading chosen opens nothing: the user closes it as any other.
  useEffect(() => {
    if (guidelineOf(shown)) openGroup(shown);
    // Only when the order changes.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [order]);
  // Opening a guideline: its row, its group open, its detail from the top.
  const open = (id: string, role?: string) => {
    const under = role && order === 'role' ? (`g:${role}:${id}` as Row) : null;
    const target = rowOf(tree, id, under);
    if (!target) return;
    setRow(target);
    openGroup(target);
    detail.current?.scrollTo?.({ top: 0 });
  };
  // A guideline asked for from another panel: handled once.
  useEffect(() => {
    if (!reveal || !catalogue) return;
    onRevealed?.();
    open(reveal.id, reveal.role);
    setPane('detail');
    // As a term opened from Element Properties: the focus follows, once its
    // row is drawn (below).
    if (reveal.focus) setFocusAfter(true);
    // `open` reads the tree of this render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [reveal, catalogue, onRevealed]);
  // The focus asked for: on the row chosen once its group is open and it is
  // drawn, or on the way back where the list is not shown.
  const [focusAfter, setFocusAfter] = useState(false);
  useEffect(() => {
    if (!focusAfter) return;
    const shownRow = list.current?.querySelector<HTMLElement>('[aria-selected="true"]');
    const group = groupOf(shown);
    if (!shownRow && group && closed.has(group)) return;
    setFocusAfter(false);
    if (shownRow && shownRow.getClientRects().length > 0) {
      shownRow.scrollIntoView?.({ block: 'nearest' });
      shownRow.focus();
    } else detail.current?.querySelector<HTMLElement>('.af-glossary-back')?.focus();
    // `groupOf` reads the tree of this render.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focusAfter, shown, closed, pane]);
  // One pane at a time in a narrow dock: to the detail with its way back
  // focused, and back to the list with its row focused.
  const toDetail = () => {
    if (!selected) return;
    setPane('detail');
    requestAnimationFrame(() => {
      const back = detail.current?.querySelector<HTMLElement>('.af-glossary-back');
      if (back && back.getClientRects().length > 0) back.focus();
    });
  };
  const toList = () => {
    setPane('list');
    requestAnimationFrame(() => list.current?.querySelector<HTMLElement>('[aria-selected="true"]')?.focus());
  };

  if (guidelines === 'unavailable') {
    return (
      <div className="af-guidelines" data-testid="guidelines-panel">
        <p className="datum-meta af-dock-empty">{t('sccgUnavailable')}</p>
      </div>
    );
  }
  if (!catalogue) return <div className="af-guidelines" data-testid="guidelines-panel" />;
  const guideline = selected ? catalogue.guidelines.find((each) => each.id === selected) : undefined;
  const groups = new Set(tree.map((group) => group.value));
  const expanded = new Set<Row>([...groups].filter((group) => !closed.has(group)));
  return (
    <div className="af-guidelines af-glossary" data-pane={pane} data-testid="guidelines-panel">
      <div className="af-glossary-bar">
        <SegmentedControl
          legend={t('sccgOrder')}
          showLegend={false}
          options={[
            { value: 'category', label: t('sccgByCategory') },
            { value: 'role', label: t('sccgByRole') },
          ]}
          value={order}
          onChange={(next) => {
            onOrder(next);
            setPane('list');
          }}
        />
        <span className="datum-meta">{t('sccgCount', { count: catalogue.guidelines.length })}</span>
      </div>
      <div className="af-glossary-body">
        <div
          className="af-glossary-list"
          ref={list}
          data-testid="guidelines-list"
          onKeyDown={(event) => {
            if (event.key === 'Enter') toDetail();
          }}
          onDoubleClick={toDetail}
        >
          <Tree
            label={t('sccgGuidelines')}
            nodes={tree}
            selected={shown}
            onSelect={(value) => {
              setRow(value);
              if (guidelineOf(value)) detail.current?.scrollTo?.({ top: 0 });
            }}
            expanded={expanded}
            // The groups closed in the other order are kept.
            onExpandedChange={(next) => setClosed((before) => new Set([...[...before].filter((group) => !groups.has(group)), ...[...groups].filter((group) => !next.has(group))]))}
          />
        </div>
        <div
          className="af-glossary-detail"
          ref={detail}
          data-testid="guidelines-detail"
          onKeyDown={(event) => {
            if (event.key === 'Escape' && pane === 'detail') toList();
          }}
        >
          <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={toList}>
            {t('glossaryBack')}
          </Button>
          {guideline ? (
            <GuidelineDetail guideline={guideline} guidelines={catalogue} language={language} t={t} onOpen={open} fileOn={fileOn} />
          ) : (
            <p className="datum-meta">{t('sccgChoose')}</p>
          )}
          <p className="datum-meta af-guidelines-credit" data-testid="guidelines-credit">
            {t('sccgCredit', { title: catalogue.title, version: catalogue.sccgVersion, copyright: catalogue.copyright })}{' '}
            <ExternalLink href={catalogue.licence.url} {...opener.link(catalogue.licence.url)}>
              {t('sccgLicence', { licence: catalogue.licence.id.replace(/-/g, ' ') })}
            </ExternalLink>
          </p>
        </div>
      </div>
    </div>
  );
}

/** The node selected, which a guideline can be filed on as a finding (FI8). */
export interface FileOn {
  /** As the interface names it, such as "Goal G3". */
  name: string;
  /** The profile its role chooses. */
  profile: string;
  onFile: (guideline: string) => void;
  /**
   * The node is no longer selected: another is, whose details are still
   * being read (#737). Filing is unavailable until they come.
   */
  waiting?: boolean;
}

/** A guideline whole (SG4): everything the catalogue says of it, as published. */
function GuidelineDetail({
  guideline,
  guidelines,
  language,
  t,
  onOpen,
  fileOn,
}: {
  guideline: Guideline;
  guidelines: Guidelines;
  language: Language;
  t: T;
  onOpen: (id: string) => void;
  fileOn: FileOn | null;
}) {
  // A guideline of the selected node's profile can be filed on it.
  const fileable = fileOn !== null && guidelines.profiles.some((profile) => profile.id === fileOn.profile && profile.guidelineIds.includes(guideline.id));

  const category = guidelines.categories.find((each) => each.id === guideline.category);
  const replaces = guidelines.retired.filter((retired) => retired.replacedBy.includes(guideline.id));
  const profiles = guidelines.profiles.filter((profile) => profile.guidelineIds.includes(guideline.id));
  const known = (id: string) => guidelines.guidelines.some((each) => each.id === id);
  return (
    <article className="af-guideline" data-testid="guideline-detail" lang="en">
      <h3 className="af-guideline-title">
        <span className="datum-mono">{guideline.id}</span> {guideline.title}
      </h3>
      {category && <p className="datum-meta">{category.title}</p>}
      {fileable && fileOn && (
        <p lang={language}>
          <Button data-testid="guideline-file" unavailable={fileOn.waiting} onClick={() => !fileOn.waiting && fileOn.onFile(guideline.id)}>
            {t('reviewFileOn', { node: fileOn.name })}
          </Button>
        </p>
      )}
      <blockquote className="af-guideline-rule" data-testid="guideline-rule">
        {guideline.shortRule}
      </blockquote>
      <p>{guideline.statement}</p>
      <Section language={language} title={t('sccgRationale')}>
        <p>{guideline.rationale}</p>
      </Section>
      {guideline.reviewPrompts.length > 0 && (
        <Section language={language} title={t('sccgPrompts')}>
          <ul>
            {guideline.reviewPrompts.map((prompt) => (
              <li key={prompt}>{prompt}</li>
            ))}
          </ul>
        </Section>
      )}
      <Section language={language} title={t('sccgExample')}>
        <dl className="af-guideline-example">
          <dt>{t('sccgExampleBad')}</dt>
          <dd>{guideline.examples.bad}</dd>
          <dt>{t('sccgExampleProblem')}</dt>
          <dd>{guideline.examples.problem}</dd>
          <dt>{t('sccgExampleGood')}</dt>
          <dd>{guideline.examples.good}</dd>
        </dl>
      </Section>
      {guideline.repairs.length > 0 && (
        <Section language={language} title={t('sccgRepair')}>
          <ul>
            {guideline.repairs.map((repair) => (
              <li key={`${repair.action} ${repair.statement}`}>{repair.statement}</li>
            ))}
          </ul>
        </Section>
      )}
      {guideline.distinguishFrom.length > 0 && (
        <Section language={language} title={t('sccgDistinguish')}>
          <ul data-testid="guideline-distinguish">
            {guideline.distinguishFrom.map((other) => (
              <li key={other.id}>
                {known(other.id) ? (
                  <ReferenceLink mono onClick={() => onOpen(other.id)}>
                    {other.id}
                  </ReferenceLink>
                ) : (
                  <span className="datum-mono">{other.id}</span>
                )}
                {': '}
                {other.note}
              </li>
            ))}
          </ul>
        </Section>
      )}
      {replaces.length > 0 && (
        <Section language={language} title={t('sccgReplaces')}>
          <ul data-testid="guideline-replaces">
            {replaces.map((retired) => (
              <li key={retired.id}>
                <span className="datum-mono">{retired.id}</span> {retired.title}: {retired.note}
              </li>
            ))}
          </ul>
        </Section>
      )}
      {profiles.length > 0 && (
        <Section language={language} title={t('sccgReviewedIn')}>
          <p data-testid="guideline-roles" lang={language}>
            {profiles.map((profile, index) => (
              <span key={profile.id}>
                {index > 0 && t('partSeparator')}
                {profile.roles.map((role) => roleText(role, t)).join(t('listSeparator'))} (<span lang="en">{profile.displayName}</span>)
              </span>
            ))}
          </p>
        </Section>
      )}
      {guideline.references.length > 0 && (
        <Section language={language} title={t('sccgReferences')}>
          <ul>
            {guideline.references.map((reference) => (
              <li key={`${reference.source} ${reference.clauses.join(',')}`}>
                {reference.name}
                {reference.clauses.length > 0 && ` ${codeList(reference.clauses)}`}
              </li>
            ))}
          </ul>
        </Section>
      )}
    </article>
  );
}

/** A part of a guideline: its heading in the interface language, its text as published (SG8). */
function Section({ title, language, children }: { title: string; language: Language; children: ReactNode }) {
  return (
    <section className="af-guideline-section">
      <h4 lang={language}>{title}</h4>
      {children}
    </section>
  );
}
