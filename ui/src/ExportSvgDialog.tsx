// File ▸ Export ▸ Diagram as SVG… (X1 and X2 of docs/roadmap/diagram-export.md):
// what to draw, the diagram shown or every module as a file of its own
// (DX6); whether the diagram shown is split at nodes the user picks, in its
// picture or its list, each fragment a file with a name (DX7, DX9), as was
// chosen for this case's diagram last time (DX8); and the look, light unless
// dark is chosen (DX5). The core draws the files from the same geometry as
// the canvas; the desktop then asks where to save them, and the browser
// downloads them. Nothing is sent anywhere.
//
// No sentence stands in it (U6 of docs/roadmap/ui-text.md): how many files
// and the .zip are said by the choice of modules and by the Export button
// (R12), how to pick where to split by a (?) beside Split. A case's text in
// it, the module's name and each node's, is in a span of its own with its
// language (WCAG 3.1.2, #1190).

import { useMemo, useState, type ReactNode } from 'react';

import type { Diagram, ExportScope, ExportSplitOffer, ExportTheme, OutlineRow, Package } from './core/Core';
import { caseText, quoting, slot } from './caseText';
import { Button, Checkbox, Dialog, Field, HelpTip, SegmentedControl } from './design';
import { SplitPicture } from './export/SplitPicture';
import { candidates as cutCandidates, keptAgainst, toggleCut, type Candidate, type KeptSplit } from './exportSplit';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

type SplitChoice = 'one' | 'split';

/** At most this many nodes are listed at once: a filter narrows a longer list. */
export const LISTED = 200;

/**
 * How many files every module makes, as the core makes them (`export_views`
 * in af-api): one for each package that opens a diagram, and one more for
 * the architecture of each module that holds modules.
 */
export function moduleFiles(packages: readonly Package[]): number {
  // A pattern's copy opens as the pattern's diagram, which no export takes (TP14).
  return packages.reduce((files, item) => files + (item.opens && !item.pattern ? 1 : 0) + (item.architecture && item.holdsModules ? 1 : 0), 0);
}

/** What the Export button says it will make (R12): one file, the files of a split in a .zip, or every module's. */
export function exportLabel(scope: ExportScope, splitting: boolean, cuts: number, t: T): string {
  if (scope === 'modules') return t('exportSvgExportModules');
  if (splitting && cuts > 0) return t('exportSvgExportZip', { count: cuts + 1 });
  return t('exportSvgExport');
}

/** The `lang` of a module's name as the choice of the diagram shown says it: undefined for none, which the interface's words stand for. */
export function shownModuleLanguage(item: Package | undefined): string | null | undefined {
  return item?.name?.trim() ? item.nameLanguage : undefined;
}

/** A node to cut at, as its checkbox names it: its identifier, then what it says in its language. */
export function candidateLabel(candidate: Candidate): ReactNode {
  return candidate.name ? (
    <>
      {candidate.identifier} {caseText(candidate.name, candidate.language)}
    </>
  ) : (
    candidate.identifier
  );
}

/** Where a fragment starts, as its name field's hint says it: the node, what it says in its language. */
export function fragmentFrom(candidate: Candidate | undefined, node: string, t: T): ReactNode {
  if (!candidate) return t('exportSplitFrom', { node });
  if (!candidate.name) return t('exportSplitFrom', { node: candidate.identifier });
  return quoting(t('exportSplitFrom', { node: `${candidate.identifier} ${slot(0)}` }), [{ text: candidate.name, language: candidate.language }]);
}

/** The choice of the diagram shown: the module's name in its language (undefined: the interface's words), or the whole case. */
export function shownLabel(shown: string | null, language: string | null | undefined, t: T): ReactNode {
  if (shown === null) return t('exportSvgShown', { name: t('exportSvgWholeCase') });
  if (language === undefined) return t('exportSvgShown', { name: shown });
  // `quoting`'s one inline box: DATUM lays a segment's label out as flex items, which would part the words from the name.
  return quoting(t('exportSvgShown', { name: slot(0) }), [{ text: shown, language }]);
}

export function ExportSvgDialog({
  shown,
  shownLanguage,
  modules,
  files,
  diagram,
  outline,
  kept,
  offer,
  t,
  onExport,
  onClose,
}: {
  /** The name of the module shown, or null for the whole case. */
  shown: string | null;
  /** The `lang` of `shown`: null for a name with none, marked English (#1307), undefined for the interface's words (an unnamed module's). */
  shownLanguage?: string | null;
  /** How many modules (argument packages) the case has. */
  modules: number;
  /** How many files every module makes: `moduleFiles`. */
  files: number;
  /** The diagram shown, which the split is picked on. */
  diagram: Diagram | null;
  /** The Argument Navigator's rows: the argument's order. */
  outline: readonly OutlineRow[];
  /** The split kept for this case's diagram shown, from the last export. */
  kept: KeptSplit;
  /** What the core offers to split the diagram shown at, and the start of the files' names: `brake` of `brake-1.svg`. */
  offer: ExportSplitOffer;
  t: T;
  /** Export, with the split as the dialog leaves it, to be kept. */
  onExport: (scope: ExportScope, theme: ExportTheme, split: KeptSplit) => void;
  onClose: () => void;
}) {
  const offered = useMemo(() => (diagram ? cutCandidates(diagram, outline, offer.cuts) : []), [diagram, outline, offer]);
  const stem = offer.stem;
  // The cuts kept, against the diagram now: one whose node is gone is dropped, and said so.
  const [{ split: initial, dropped }] = useState(() => keptAgainst(kept, offered));
  const [scope, setScope] = useState<ExportScope>('shown');
  const [theme, setTheme] = useState<ExportTheme>('light');
  const [split, setSplit] = useState<KeptSplit>(initial);
  const [filter, setFilter] = useState('');
  const canSplit = scope === 'shown' && offered.length > 0;
  const splitting = canSplit && split.on;
  const candidateIds = useMemo(() => new Set(offered.map((candidate) => candidate.id)), [offered]);
  const chosen = useMemo(() => new Set(split.cuts.map((cut) => cut.node)), [split]);
  const wanted = filter.trim().normalize('NFKC').toLowerCase();
  const matching = wanted
    ? offered.filter((candidate) => `${candidate.identifier} ${candidate.name}`.normalize('NFKC').toLowerCase().includes(wanted))
    : offered;
  const listed = matching.slice(0, LISTED);
  const fallback = (n: number) => t('exportSplitFragment', { n });
  const toggle = (node: string) => setSplit((now) => toggleCut(now, node, offered));
  const named = (index: number, name: string) =>
    setSplit((now) =>
      index === 0 ? { ...now, first: name } : { ...now, cuts: now.cuts.map((cut, at) => (at === index - 1 ? { ...cut, name } : cut)) },
    );
  const fragments = split.cuts.length + 1;
  const labelOf = (node: string) =>
    fragmentFrom(
      offered.find((each) => each.id === node),
      node,
      t,
    );
  return (
    <Dialog
      title={t('exportSvgTitle')}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      className={splitting ? 'af-export-svg-dialog af-export-svg-dialog-split' : 'af-export-svg-dialog'}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="export-svg-export" onClick={() => onExport(scope, theme, split)}>
            {exportLabel(scope, splitting, split.cuts.length, t)}
          </Button>
        </>
      )}
    >
      <SegmentedControl<ExportScope>
        legend={t('exportSvgWhat')}
        showLegend
        name="export-svg-scope"
        options={[
          { value: 'shown', label: shownLabel(shown, shownLanguage, t) },
          {
            value: 'modules',
            label: t('exportSvgModules', { count: files }),
            // Never offered as "(0 files)": the core refuses an export of no view (AF-EXPORT-004).
            unavailable: modules === 0 || files === 0 ? t('exportSvgNoModules') : undefined,
          },
        ]}
        value={scope}
        onChange={setScope}
        className="af-export-svg-scope"
      />
      {/* Split's legend is drawn here with its (?), outside the group, so the tip is not part of the group's name. */}
      <div className="af-export-svg-split-group">
        <span className="af-mark-legend datum-field-label">
          <span aria-hidden>{t('exportSplitLegend')}</span>
          <HelpTip label={t('exportSplitAbout')} text={t('exportSplitHint')} data-testid="export-split-tip" />
        </span>
        <SegmentedControl<SplitChoice>
          legend={t('exportSplitLegend')}
          name="export-svg-split"
          options={[
            { value: 'one', label: t('exportSplitNone') },
            {
              value: 'split',
              label: t('exportSplitAt'),
              unavailable: scope !== 'shown' ? t('exportSplitOnlyShown') : offered.length === 0 ? t('exportSplitNothingToCut') : undefined,
            },
          ]}
          value={splitting ? 'split' : 'one'}
          onChange={(choice) => setSplit((now) => ({ ...now, on: choice === 'split' }))}
          className="af-export-svg-split"
        />
      </div>
      {scope === 'shown' && dropped > 0 && (
        <p className="datum-meta" role="status" data-testid="export-split-dropped">
          {t('exportSplitDropped', { count: dropped })}
        </p>
      )}
      {splitting && diagram && (
        <div className="af-export-split" data-testid="export-split">
          <SplitPicture diagram={diagram} candidates={candidateIds} chosen={chosen} label={t('exportSplitPicture')} onToggle={toggle} />
          <div className="af-export-split-pick">
            <div className="af-export-split-nodes">
              <Field
                label={t('exportSplitFilter')}
                value={filter}
                autoComplete="off"
                spellCheck={false}
                onChange={(event) => setFilter(event.target.value)}
                data-testid="export-split-filter"
              />
              <div className="af-export-split-list" role="group" aria-label={t('exportSplitNodes')} data-testid="export-split-nodes">
                {listed.map((candidate) => (
                  <Checkbox
                    key={candidate.id}
                    label={candidateLabel(candidate)}
                    checked={chosen.has(candidate.id)}
                    onChange={() => toggle(candidate.id)}
                  />
                ))}
                {matching.length === 0 && <p className="datum-meta">{t('exportSplitNoMatch', { text: filter.trim() })}</p>}
              </div>
              {matching.length > listed.length && (
                <p className="datum-meta" data-testid="export-split-more">
                  {t('exportSplitMore', { shown: listed.length, count: matching.length })}
                </p>
              )}
            </div>
            <ol className="af-export-split-files" aria-label={t('exportSplitFiles')} data-testid="export-split-files">
              {Array.from({ length: fragments }, (_, index) => {
                const cut = index === 0 ? null : split.cuts[index - 1]!;
                const name = index === 0 ? split.first : cut!.name;
                return (
                  <li key={cut?.node ?? ':first'}>
                    <Field
                      label={t('exportSplitFileName', { file: split.cuts.length === 0 ? `${stem}.svg` : `${stem}-${index + 1}.svg` })}
                      value={name ?? ''}
                      placeholder={fallback(index + 1)}
                      autoComplete="off"
                      onChange={(event) => named(index, event.target.value)}
                      hint={cut ? labelOf(cut.node) : t('exportSplitTop')}
                    />
                  </li>
                );
              })}
            </ol>
          </div>
        </div>
      )}
      <SegmentedControl<ExportTheme>
        legend={t('exportSvgLook')}
        showLegend
        name="export-svg-theme"
        options={[
          { value: 'light', label: t('themeLight') },
          { value: 'dark', label: t('themeDark') },
        ]}
        value={theme}
        onChange={setTheme}
        className="af-export-svg-theme"
      />
    </Dialog>
  );
}
