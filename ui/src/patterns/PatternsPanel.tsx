// The Patterns tab of the bottom dock (pattern templates plan, T6; TP9): the
// pattern library, by where each pattern comes from (shipped with the
// application, each of the desktop's folders, the files picked in this
// browser), each with its name and version, and the one selected with its
// identifier, what is wrong with it, and what it is for, when it can be used
// and what it leaves open. From here a pattern is opened,
// as a file is, or used on the Goal selected in the case open (Use pattern…).
// The layout is the Glossary's: the list beside the detail, one of them at a
// time when the dock is narrow.

import { useEffect, useId, useMemo, useRef, useState, type ReactNode } from 'react';
import { Button, ChevronLeft, CircleX, Folder, Plus, PropertyGrid, PropertyRow, Trash, Tree, TriangleExclamationPoint, type TreeNode } from '../design';
import { caseText, langOf, quoting, slot, type Quoted } from '../shared/caseText';
import type { Language, MessageKey } from '../i18n/messages';
import { problemWords } from '../panels/problemWords';
import { marked, type AddedFiles, type LibraryEntry, type LibraryGroup } from './patternLibrary';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A tree row's value: a group, or a pattern, by its key. */
type Row = `g:${string}` | `p:${string}`;

/** How the user adds to the library: the desktop's folders, or the browser's files. */
export type Adds = 'folders' | 'files';

export interface PatternsPanelProps {
  groups: readonly LibraryGroup[];
  reading: boolean;
  adds: Adds;
  t: T;
  language: Language;
  /** Why Use pattern… cannot use `entry` now, or null when it can; undefined while that is asked. */
  whyNotUse: (entry: LibraryEntry) => string | null | undefined;
  onUse: (entry: LibraryEntry) => void;
  onOpen: (entry: LibraryEntry) => void;
  onAddFolder: () => void;
  /** The files the browser's file input chose: answers the names of those not kept. */
  onAddFiles: (files: File[]) => Promise<AddedFiles>;
  onRemove: (id: string) => Promise<boolean>;
}

/** The last part of a folder's path: what its row says. */
export function folderName(location: string): string {
  const parts = location.split(/[\\/]+/).filter(Boolean);
  return parts[parts.length - 1] ?? location;
}

/**
 * A group's name, as its row and a clash say it: a folder by the last part
 * of its path, or by its whole path when another folder of `groups` ends
 * the same.
 */
export function groupName(group: LibraryGroup, t: T, groups: readonly LibraryGroup[] = []): string {
  if (group.kind === 'shipped') return t('patternsShipped');
  if (group.kind === 'picked') return t('patternsPicked');
  const location = group.location ?? group.source ?? '';
  const name = folderName(location);
  const shared = groups.some((other) => other !== group && other.kind === 'folder' && folderName(other.location ?? other.source ?? '') === name);
  return shared ? location : name;
}

/** A pattern's name: its own, else its file's. */
export function entryName(entry: LibraryEntry): string {
  return entry.summary.name?.trim() || entry.file.name;
}

/** The language of `entryName`'s text: undefined for its file's name, which is the computer's (#1190). */
function entryLanguage(entry: LibraryEntry): string | null | undefined {
  return entry.summary.name?.trim() ? entry.summary.nameLanguage : undefined;
}

/** Where another pattern is, for a clash: its name, version and group. */
function clashText(key: string, groups: readonly LibraryGroup[], t: T, quote: (entry: LibraryEntry) => string): string {
  for (const group of groups) {
    const entry = group.entries.find((each) => each.key === key);
    if (entry) return t('patternsClashWhere', { name: quote(entry), group: groupName(group, t, groups) });
  }
  return key;
}

/** Where the patterns of `keys`, which clash with this one, are: each name in its language (#1190). */
export function clashesShown(keys: readonly string[], groups: readonly LibraryGroup[], t: T): ReactNode {
  const quoted: Quoted[] = [];
  const quote = (entry: LibraryEntry) => {
    quoted.push({ text: entryName(entry), language: entryLanguage(entry) });
    return slot(quoted.length - 1);
  };
  return quoting(t('patternsClash', { where: keys.map((key) => clashText(key, groups, t, quote)).join(t('listSeparator')) }), quoted);
}

/**
 * The bar's Remove: a folder, the folder of the pattern selected, or a copy
 * picked; or why there is nothing to remove.
 */
export function removal(
  adds: Adds,
  group: LibraryGroup | null,
  entry: LibraryEntry | null,
): { removing: { id: string; label: MessageKey } | null; reason: MessageKey | undefined } {
  if (adds === 'folders' && group?.kind === 'folder' && group.source) return { removing: { id: group.source, label: 'patternsRemoveFolder' }, reason: undefined };
  if (adds === 'files' && entry?.kind === 'picked') return { removing: { id: entry.file.id, label: 'patternsRemoveFile' }, reason: undefined };
  if (group?.kind === 'shipped') return { removing: null, reason: 'patternsShippedStays' };
  // The files added in the browser are removed one by one.
  if (group?.kind === 'picked') return { removing: null, reason: 'patternsChooseFile' };
  return { removing: null, reason: 'patternsNothingChosen' };
}

export function PatternsPanel({ groups, reading, adds, t, language, whyNotUse, onUse, onOpen, onAddFolder, onAddFiles, onRemove }: PatternsPanelProps) {
  const [selected, setSelected] = useState<Row | null>(null);
  const [pane, setPane] = useState<'list' | 'detail'>('list');
  const [closed, setClosed] = useState<ReadonlySet<string>>(new Set());
  const [refused, setRefused] = useState<AddedFiles>({ refused: [], unkept: [] });
  const [notRemoved, setNotRemoved] = useState<string | null>(null);
  const lastAdd = useRef(0);
  const lastRemoval = useRef(0);
  const input = useRef<HTMLInputElement>(null);

  const entries = useMemo(() => groups.flatMap((group) => group.entries), [groups]);
  const entry = selected?.startsWith('p:') ? (entries.find((each) => `p:${each.key}` === selected) ?? null) : null;
  const group = selected?.startsWith('g:')
    ? (groups.find((each) => `g:${each.key}` === selected) ?? null)
    : entry
      ? (groups.find((each) => each.key === entry.group) ?? null)
      : null;
  // A pattern gone from the library (removed, or its file gone): nothing is selected.
  useEffect(() => {
    if (selected && !entry && !(selected.startsWith('g:') && group)) setSelected(null);
  }, [selected, entry, group]);

  const nodes = useMemo<TreeNode<Row>[]>(
    () =>
      groups
        .filter((each) => each.kind !== 'picked' || each.entries.length > 0)
        .map((each) => ({
          value: `g:${each.key}` as Row,
          label: groupName(each, t, groups),
          icon: each.kind === 'folder' ? <Folder aria-hidden="true" /> : undefined,
          meta: each.found ? undefined : t('patternsFolderGone'),
          children: each.entries.map((one) => ({
            value: `p:${one.key}` as Row,
            label: caseText(entryName(one), entryLanguage(one)),
            textValue: entryName(one),
            // The mark after the name and version, so that the row is read by its name first.
            meta:
              one.summary.version || marked(one) ? (
                <span className="af-patterns-meta">
                  {one.summary.version}
                  {marked(one) && <Mark entry={one} t={t} />}
                </span>
              ) : undefined,
          })),
        })),
    [groups, t],
  );
  const expanded = useMemo(() => new Set(nodes.map((node) => node.value).filter((value) => !closed.has(value))), [nodes, closed]);

  const { removing, reason: removeReason } = removal(adds, group, entry);

  // An earlier answer must not replace the latest one of its kind. An add
  // and a removal each say what failed, and take away their own news alone.
  const beginAdd = () => {
    setRefused({ refused: [], unkept: [] });
    return ++lastAdd.current;
  };
  const beginRemoval = () => {
    setNotRemoved(null);
    return ++lastRemoval.current;
  };
  const remove = async () => {
    if (!removing) return;
    const mine = beginRemoval();
    const removed = await onRemove(removing.id);
    if (!removed && mine === lastRemoval.current) setNotRemoved(entry?.file.name ?? '');
  };
  const add = () => {
    // A file chooser cancelled is no action: what is on its way is still said.
    if (adds !== 'folders') return input.current?.click();
    beginAdd();
    onAddFolder();
  };

  return (
    <div className="af-glossary af-patterns" data-pane={pane} data-testid="patterns-panel">
      <div className="af-glossary-bar">
        <span className="af-glossary-actions">
          <Button icon={<Plus />} onClick={add} data-testid="patterns-add">
            {t(adds === 'folders' ? 'patternsAddFolder' : 'patternsAddFiles')}
          </Button>
          <Button
            icon={<Trash />}
            unavailable={removing === null}
            reason={removeReason && t(removeReason)}
            onClick={() => void remove()}
            data-testid="patterns-remove"
          >
            {t(removing?.label ?? (adds === 'folders' ? 'patternsRemoveFolder' : 'patternsRemoveFile'))}
          </Button>
        </span>
        {reading && (
          <span className="datum-meta af-patterns-reading" role="status">
            {t('patternsReading')}
          </span>
        )}
        <input
          ref={input}
          type="file"
          accept=".sacm,.xmi,.xml"
          multiple
          hidden
          data-testid="patterns-file"
          onChange={(event) => {
            const files = Array.from(event.target.files ?? []);
            event.target.value = '';
            if (files.length === 0) return;
            const mine = beginAdd();
            void onAddFiles(files).then((answer) => {
              if (mine === lastAdd.current) setRefused(answer);
            });
          }}
        />
      </div>
      {/* Mounted from the start, so what is said in it is announced. */}
      <div className="af-patterns-refusal" role="alert" data-testid="patterns-refused">
        {notRemoved !== null && (
          <p className="af-glossary-refusal">
            <CircleX aria-hidden="true" />
            {adds === 'folders' ? t('patternsFolderNotRemoved') : t('patternsNotRemoved', { name: notRemoved })}
          </p>
        )}
        {refused.refused.length > 0 && (
          <p className="af-glossary-refusal">
            <CircleX aria-hidden="true" />
            {t('patternsNotPatterns', { names: refused.refused.join(t('listSeparator')), count: refused.refused.length })}
          </p>
        )}
        {refused.unkept.length > 0 && (
          <p className="af-glossary-refusal">
            <CircleX aria-hidden="true" />
            {t('patternsNotKept', { names: refused.unkept.join(t('listSeparator')), count: refused.unkept.length })}
          </p>
        )}
      </div>
      <div className="af-glossary-body">
        <div
          className="af-glossary-list"
          data-testid="patterns-list"
          onKeyDown={(event) => {
            if (event.key === 'Enter' && selected) setPane('detail');
          }}
          onDoubleClick={() => selected && setPane('detail')}
        >
          <Tree
            label={t('patternsPanel')}
            nodes={nodes}
            selected={selected}
            onSelect={setSelected}
            expanded={expanded}
            onExpandedChange={(open) => setClosed(new Set(nodes.map((node) => node.value).filter((value) => !open.has(value))))}
          />
        </div>
        <div
          className="af-glossary-detail"
          data-testid="patterns-detail"
          onKeyDown={(event) => {
            if (event.key === 'Escape' && pane === 'detail') setPane('list');
          }}
        >
          <Button variant="ghost" icon={<ChevronLeft />} className="af-glossary-back" onClick={() => setPane('list')}>
            {t('glossaryBack')}
          </Button>
          {entry ? (
            <EntryDetail entry={entry} groups={groups} t={t} language={language} whyNot={whyNotUse(entry)} onUse={() => onUse(entry)} onOpen={() => onOpen(entry)} />
          ) : group ? (
            <GroupDetail group={group} t={t} />
          ) : (
            <p className="datum-meta af-dock-empty">{t('elementPropertiesEmpty')}</p>
          )}
        </div>
      </div>
    </div>
  );
}

/** What a pattern's mark says: each of its errors, warnings and clash that applies. */
export function markLabel(entry: LibraryEntry, t: T): string {
  const reasons: MessageKey[] = [];
  if (entry.summary.counts.errors > 0) reasons.push('patternsHasErrors');
  if (entry.summary.counts.warnings > 0) reasons.push('patternsHasWarnings');
  if (entry.clashes.length > 0) reasons.push('patternsClashMark');
  return reasons.map((key) => t(key)).join(t('listSeparator'));
}

/** A pattern's mark in the list: an error, or a warning or a clash; its words are its name for a screen reader. */
function Mark({ entry, t }: { entry: LibraryEntry; t: T }) {
  const error = entry.summary.counts.errors > 0;
  const label = markLabel(entry, t);
  return (
    <span className={error ? 'af-patterns-mark af-patterns-error' : 'af-patterns-mark'} role="img" aria-label={label} title={label}>
      {error ? <CircleX aria-hidden="true" /> : <TriangleExclamationPoint aria-hidden="true" />}
    </span>
  );
}

/** A pattern of the library, chosen. Exported for its test. */
export function EntryDetail({
  entry,
  groups,
  t,
  language,
  whyNot,
  onUse,
  onOpen,
}: {
  entry: LibraryEntry;
  groups: readonly LibraryGroup[];
  t: T;
  language: Language;
  whyNot: string | null | undefined;
  onUse: () => void;
  onOpen: () => void;
}) {
  const { summary } = entry;
  const nameId = useId();
  const group = groups.find((each) => each.key === entry.group);
  const wrong = summary.problems.filter((problem) => problem.severity !== 'info');
  const none = t('propertyNone');
  return (
    <div className="af-patterns-entry" data-testid="patterns-entry">
      <h3 className="af-patterns-name" id={nameId} lang={langOf(entryLanguage(entry))}>
        {entryName(entry)}
      </h3>
      <div className="af-patterns-actions" role="group" aria-label={t('patternsActions')} aria-describedby={nameId}>
        <Button variant="primary" unavailable={whyNot !== null} reason={whyNot ?? undefined} onClick={onUse} data-testid="patterns-use">
          {t('usePattern')}
        </Button>
        <Button onClick={onOpen} data-testid="patterns-open">
          {t('patternsOpen')}
        </Button>
      </div>
      {/* Before the description, which may be long: what is wrong is in sight. */}
      {entry.clashes.length > 0 && (
        <Said icon={<TriangleExclamationPoint aria-hidden="true" />} testid="patterns-clash">
          {clashesShown(entry.clashes, groups, t)}
        </Said>
      )}
      {wrong.length > 0 && (
        <ul className="af-patterns-problems" aria-label={t('problems')} data-testid="patterns-problems">
          {wrong.map((problem, at) => (
            <li key={at} className={problem.severity === 'error' ? 'af-patterns-error' : undefined}>
              {problem.severity === 'error' ? <CircleX aria-hidden="true" /> : <TriangleExclamationPoint aria-hidden="true" />}
              <span>{problemWords(problem, language)}</span>
            </li>
          ))}
        </ul>
      )}
      <PropertyGrid data-values="text" className="af-properties" data-testid="patterns-properties">
        <PropertyRow label={t('patternIdentifier')} value={summary.identifier ?? none} mono />
        <PropertyRow label={t('patternVersion')} value={summary.version ?? none} />
        <PropertyRow label={t('patternIntent')} value={summary.intent !== null ? caseText(summary.intent, summary.intentLanguage) : none} />
        <PropertyRow label={t('patternApplicability')} value={summary.applicability !== null ? caseText(summary.applicability, summary.applicabilityLanguage) : none} />
        <PropertyRow label={t('patternConsequences')} value={summary.consequences !== null ? caseText(summary.consequences, summary.consequencesLanguage) : none} />
        <PropertyRow label={t('patternsFile')} value={entry.file.name} mono />
        <PropertyRow label={t('patternsFrom')} value={group ? (group.location ?? groupName(group, t)) : none} />
      </PropertyGrid>
    </div>
  );
}

function Said({ icon, testid, children }: { icon: ReactNode; testid: string; children: ReactNode }) {
  return (
    <p className="af-patterns-said" data-testid={testid}>
      {icon}
      <span>{children}</span>
    </p>
  );
}

function GroupDetail({ group, t }: { group: LibraryGroup; t: T }) {
  return (
    <div className="af-patterns-entry" data-testid="patterns-group">
      <h3 className="af-patterns-name">{groupName(group, t)}</h3>
      <PropertyGrid data-values="text" className="af-properties">
        {group.location && <PropertyRow label={t('patternsLocation')} value={group.location} mono />}
        <PropertyRow label={t('patternsCountLabel')} value={group.found ? t('patternsCount', { count: group.entries.length }) : t('patternsFolderGone')} />
      </PropertyGrid>
    </div>
  );
}
