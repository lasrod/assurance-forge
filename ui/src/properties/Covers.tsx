// What a cited report covers (#1489, WC4 of docs/roadmap/change-impact.md):
// the components, requirements or conditions it examined, each at a version,
// kept in the case file (V37, W106). They are rows of the report's own
// fields, after its date: the thing covered is the label, its version the
// field. A change file names each by its key, which is not shown here.

import { useEffect, useId, useRef, type ReactNode } from 'react';
import type { EvidenceArtifact } from '../core/Core';
import { caseText } from '../shared/caseText';
import { Button, FieldCommand, HelpTip, LinkBroken } from '../design';
import type { MessageKey } from '../i18n/messages';
import { typesOutside } from './LanguageFields';
import { textNamed } from './keptDraft';
import { TextProperty } from './TextProperty';
import type { TextAnswer, TextOutcome } from './textDraft';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type Covered = EvidenceArtifact['covers'][number];

/** One thing a report covers: its key, null when the file gives it none, its name, and every version it is covered at. */
export interface CoveredRow {
  /** What a row is known by from one revision to the next: its key, else its id. */
  id: string;
  key: string | null;
  name: string;
  /** The language of its name; undefined for a key or an id in a name's place. */
  language: string | null | undefined;
  versions: string[];
  /** Whether it is also, or only, covered at a version not known. */
  unknown: boolean;
}

/** What a report covers, one row for each key, in the file's order: a thing covered at two versions is one row. */
export function coveredRows(covers: readonly Covered[]): CoveredRow[] {
  const rows: CoveredRow[] = [];
  for (const each of covers) {
    const version = each.version?.trim() ?? '';
    const held = each.key === null ? undefined : rows.find((row) => row.key === each.key);
    if (held) {
      if (!version) held.unknown = true;
      else if (!held.versions.includes(version)) held.versions.push(version);
      continue;
    }
    const name = each.name?.trim();
    rows.push({
      id: each.key === null ? `id:${each.input}` : `key:${each.key}`,
      key: each.key,
      name: name || (each.key ?? each.input),
      language: name ? each.nameLanguage : undefined,
      versions: version ? [version] : [],
      unknown: !version,
    });
  }
  return rows;
}

/** What the status says of a change to what a report covers: the report, the thing covered, and its version, null when it is covered no longer. */
export interface CoversSaid {
  kind: 'coversChanged';
  change: 'added' | 'version' | 'removed';
  report: string;
  reportLanguage: string | null | undefined;
  name: string;
  language: string | null | undefined;
  version: string;
}

/** What became of a change to what a report covers; `publish` says it in the status, once the focus is where it goes. */
export interface CoversAnswer {
  outcome: TextOutcome;
  code: string | null;
  publish: (() => void) | null;
}

/** Records that the report `artifact` covers `key` at `version`, or with null no longer covers it; `onMade` hears the revision an applied edit made. */
export type OnCovers = (artifact: string, key: string, version: string | null, said: CoversSaid, onMade?: (revision: number) => void) => Promise<CoversAnswer>;

export function CoversFields({
  artifact,
  label,
  report,
  covers,
  revision,
  waiting,
  onCovers,
  onAdd,
  t,
}: {
  /** The report's `Artifact`. */
  artifact: string;
  /** "Covers", numbered where several reports are shown. */
  label: string;
  /** How the report is named in the status and in the dialog. */
  report: { text: string; language: string | null | undefined };
  covers: readonly Covered[];
  revision: number | null;
  waiting: boolean;
  /** Absent where nothing is edited. */
  onCovers?: OnCovers;
  /** Opens "Add covered item…" for the report. */
  onAdd?: () => void;
  t: T;
}) {
  const rows = coveredRows(covers);
  const group = useRef<HTMLDivElement>(null);
  const labelId = `${useId()}-covers`;
  // A row stopped: once it is gone, the focus goes to the next row's field,
  // else the one before it, else the button after them; the status is said a
  // frame later, so that a screen reader does not cut it short.
  const stopped = useRef<{ artifact: string; gone: string; next: string | null; made?: number; publish: (() => void) | null; moved: boolean } | null>(null);
  const soon = (publish: () => void) => requestAnimationFrame(() => publish());
  // Gone before the answer, another node being selected: it is said all the same.
  useEffect(
    () => () => {
      const after = stopped.current;
      stopped.current = null;
      after?.publish?.();
    },
    [],
  );
  useEffect(() => {
    const after = stopped.current;
    if (!after) return;
    const there = rows.some((row) => row.id === after.gone);
    // Of another report, or taken back before it was seen: nothing is waited for (#1812).
    if (after.artifact !== artifact || (there && after.made !== undefined && revision !== null && revision >= after.made)) {
      stopped.current = null;
      after.publish?.();
      return;
    }
    if (after.moved || there) return;
    after.moved = true;
    const here = group.current;
    const at = document.activeElement;
    // Unless the person has moved on meanwhile, to a field of the list too. The field, not its command,
    // which a second Enter would press.
    if (here && (!at || at === document.body || (here.contains(at) && !typesOutside(null)))) {
      const next = after.next === null ? null : here.querySelector<HTMLElement>(`[data-covered="${CSS.escape(after.next)}"]`);
      (next?.querySelector<HTMLElement>('input') ?? next?.querySelector<HTMLElement>('button') ?? here.querySelector<HTMLElement>('[data-testid="covers-add"]'))?.focus();
    }
    if (after.publish) {
      stopped.current = null;
      soon(after.publish);
    }
  });
  const said = (row: CoveredRow, change: CoversSaid['change'], version: string): CoversSaid => ({
    kind: 'coversChanged',
    change,
    report: report.text,
    reportLanguage: report.language,
    name: row.name,
    language: row.language,
    version,
  });
  const stop = (row: CoveredRow) => {
    if (!onCovers || row.key === null || waiting) return;
    // A second press before the answer sends nothing.
    if (stopped.current?.artifact === artifact && stopped.current.gone === row.id) return;
    const at = rows.findIndex((each) => each.id === row.id);
    const after: NonNullable<typeof stopped.current> = { artifact, gone: row.id, next: (rows[at + 1] ?? rows[at - 1])?.id ?? null, publish: null, moved: false };
    stopped.current = after;
    void onCovers(artifact, row.key, null, said(row, 'removed', ''), (revision) => (after.made = revision)).then((answer) => {
      if (stopped.current !== after) {
        answer.publish?.();
        return;
      }
      if (answer.outcome !== 'applied' || !answer.publish) stopped.current = null;
      else if (after.moved) {
        stopped.current = null;
        soon(answer.publish);
      } else after.publish = answer.publish;
    }, () => {
      if (stopped.current === after) stopped.current = null;
    });
  };
  const commit =
    (row: CoveredRow) =>
    async (text: string, takes: () => boolean, onMade: (revision: number) => void): Promise<TextAnswer> => {
      if (!onCovers || row.key === null) return 'refused';
      // The core reads no version as "covers it no longer", which a field emptied must not do.
      if (text === '') return takes() ? { outcome: 'refused', reason: t('coversVersionMissing') } : 'refused';
      const answer = await onCovers(artifact, row.key, text, said(row, 'version', text), onMade);
      answer.publish?.();
      return answer.outcome;
    };
  // Its name is the case's text, in its own language, beside the interface's (#1190).
  // Its key follows where another row has the same name; the field is a version's, which its name says to a screen reader.
  const named = (row: CoveredRow): ReactNode => (
    <>
      {row.language === undefined ? <span className="datum-mono">{row.name}</span> : caseText(row.name, row.language)}
      {row.key !== null && row.key !== row.name && rows.some((other) => other.id !== row.id && other.name === row.name) && (
        <>
          {' '}
          <span className="datum-mono">{row.key}</span>
        </>
      )}
      {' '}
      <span className="af-visually-hidden">{t('coversVersionOf')}</span>
    </>
  );
  return (
    <div className="af-contents" role="group" aria-labelledby={labelId} ref={group} data-testid="element-covers">
      <div className="af-heading-tip af-covers-label">
        <span className="af-text-label" id={labelId}>
          {label}
        </span>
        <HelpTip label={t('coversAbout')} text={t('coversIs')} data-testid="element-covers-tip" />
      </div>
      {rows.map((row) => {
        const command =
          onCovers && row.key !== null ? <FieldCommand label={t('stopCovering')} icon={<LinkBroken aria-hidden />} onClick={() => stop(row)} data-testid="stop-covering" /> : undefined;
        // At two versions, or with no key to change it by, it is shown and not typed in.
        const several = row.versions.length + (row.unknown ? 1 : 0) > 1;
        const readOnly = !onCovers || row.key === null || several;
        // Where it is typed in, that no version is known is the empty field's placeholder.
        const versions = readOnly && row.unknown ? [...row.versions, t('coversVersionUnknown')] : row.versions;
        return (
          // Keyed by the report too: a version typed for one is never another's (#1812).
          <div className="af-contents af-covered" key={`${artifact}|${row.id}`} data-covered={row.id} data-testid="covered-row">
            <TextProperty
              label={named(row)}
              value={versions.join(t('listSeparator'))}
              of={revision}
              what={textNamed('covered version', artifact, row.id)}
              waiting={waiting}
              readOnly={readOnly}
              onCommit={commit(row)}
              errorLabel={t('severityError')}
              hint={readOnly ? t('coversVersionHint') : `${t('fieldHint')} ${t('coversVersionHint')}`}
              placeholder={row.unknown ? t('coversVersionUnknown') : undefined}
              mono
              action={command}
              data-testid="covered-version"
            />
          </div>
        );
      })}
      {onAdd && (
        <div className="af-covers-add">
          <Button onClick={onAdd} data-testid="covers-add">
            {t('coversAdd')}
          </Button>
        </div>
      )}
    </div>
  );
}
