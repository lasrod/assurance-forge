// The Guidelines tab of the bottom dock (milestone 3, step 5, G2; SG4, SG8,
// SG9): the SCCG catalogue built in, by category or by the element role it
// reviews, with the chosen guideline whole beside the list. The catalogue's
// text is shown as published, in English (SG8); the tab's own words are
// translated. Its attribution is the footer (SG9). The list and the detail
// are side by side; in a narrow dock, one at a time, as the Glossary's.

import { useState, type ReactNode } from 'react';
import type { Guideline, Guidelines } from './core/Core';
import { Button, ChevronLeft, ReferenceLink, SegmentedControl, Tree, type TreeNode } from './design';
import type { Language, MessageKey } from './i18n/messages';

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

export function GuidelinesPanel({
  guidelines,
  language,
  t,
  order,
  onOrder,
  selected,
  onSelect,
}: {
  guidelines: Guidelines | null;
  language: Language;
  t: T;
  order: GuidelinesOrder;
  onOrder: (order: GuidelinesOrder) => void;
  /** The guideline chosen, by id; kept by the application so that another panel can open one. */
  selected: string | null;
  onSelect: (id: string | null) => void;
}) {
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  // The row last chosen: a guideline under several roles is shown under the one chosen.
  const [chosenRow, setChosenRow] = useState<Row | null>(null);
  const [closed, setClosed] = useState<ReadonlySet<Row>>(new Set());
  if (!guidelines) return <div className="af-guidelines" data-testid="guidelines-panel" />;
  const tree = guidelineTree(guidelines, order, t);
  const row = rowOf(tree, selected, chosenRow);
  // Every group open, but those the user closed; the chosen one's always.
  const expanded = new Set<Row>(tree.map((group) => group.value).filter((group) => !closed.has(group)));
  for (const group of tree) if (group.children?.some((child) => child.value === row)) expanded.add(group.value);
  const guideline = selected ? guidelines.guidelines.find((each) => each.id === selected) : undefined;
  const open = (id: string) => {
    onSelect(id);
    setPane('detail');
  };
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
            // The guideline chosen stays in view in the other order.
            requestAnimationFrame(() => document.querySelector('.af-guidelines .af-glossary-list [aria-selected="true"]')?.scrollIntoView({ block: 'nearest' }));
          }}
        />
        <span className="datum-meta">{t('sccgCount', { count: guidelines.guidelines.length })}</span>
      </div>
      <div className="af-glossary-body">
        <div
          className="af-glossary-list"
          data-testid="guidelines-list"
          onKeyDown={(event) => {
            if (event.key === 'Enter' && guidelineOf(row)) setPane('detail');
          }}
        >
          <Tree
            label={t('sccgGuidelines')}
            nodes={tree}
            selected={row}
            onSelect={(value) => {
              setChosenRow(value);
              const id = guidelineOf(value);
              if (id) onSelect(id);
            }}
            expanded={expanded}
            onExpandedChange={(next) => setClosed(new Set(tree.map((group) => group.value).filter((group) => !next.has(group))))}
          />
        </div>
        <div
          className="af-glossary-detail"
          data-testid="guidelines-detail"
          onKeyDown={(event) => {
            if (event.key === 'Escape' && pane === 'detail') setPane('list');
          }}
        >
          <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
            {t('glossaryBack')}
          </Button>
          {guideline ? (
            <GuidelineDetail guideline={guideline} guidelines={guidelines} language={language} t={t} onOpen={open} />
          ) : (
            <p className="datum-meta">{t('sccgChoose')}</p>
          )}
          <p className="datum-meta af-guidelines-credit" data-testid="guidelines-credit">
            {t('sccgCredit', { title: guidelines.title, version: guidelines.sccgVersion, copyright: guidelines.copyright })}{' '}
            <a href={guidelines.licence.url} target="_blank" rel="noreferrer">
              {t('sccgLicence', { licence: guidelines.licence.id.replace(/-/g, ' ') })}
            </a>
          </p>
        </div>
      </div>
    </div>
  );
}

/** A guideline whole (SG4): everything the catalogue says of it, as published. */
function GuidelineDetail({
  guideline,
  guidelines,
  language,
  t,
  onOpen,
}: {
  guideline: Guideline;
  guidelines: Guidelines;
  language: Language;
  t: T;
  onOpen: (id: string) => void;
}) {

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
          <p data-testid="guideline-roles" lang={language}>{profiles.map((profile) => `${profile.roles.map((role) => roleText(role, t)).join(', ')} (${profile.displayName})`).join('; ')}</p>
        </Section>
      )}
      {guideline.references.length > 0 && (
        <Section language={language} title={t('sccgReferences')}>
          <ul>
            {guideline.references.map((reference) => (
              <li key={`${reference.source} ${reference.clauses.join(',')}`}>
                {reference.name}
                {reference.clauses.length > 0 && ` ${reference.clauses.join(', ')}`}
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
