// File ▸ Export's diagrams (X1 to X5): what is asked, and the files made with
// the interface's words.

import { useState } from 'react';
import type { ExportScope, ExportSplitOffer, ExportTheme, PageReading } from '../core/Core';
import { exportWords as exportWordsOf } from './exportWords';
import { kitReadme, kitUnopened } from './kitReadme';
import { asked as readingAsked, saveReading } from './exportReading';
import { caseKey, saveSplit, splitRequest, viewKey, type KeptSplit } from './exportSplit';
import type { Language, MessageKey } from '../i18n/messages';
import type { CaseDocument } from '../document/useDocument';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function useExports({
  core,
  fileName,
  packages,
  diagram,
  argumentPackages,
  shownArchitecture,
  language,
  t,
  doc,
}: Pick<CaseDocument, 'fileName' | 'packages' | 'diagram'> & {
  core: CaseDocument['core'];
  argumentPackages: number;
  shownArchitecture: boolean;
  language: Language;
  t: T;
  doc: Pick<CaseDocument, 'exportSvg' | 'exportPage'>;
}) {
  // File ▸ Export ▸ Diagram as SVG… (X1): the dialog, then the core's file
  // with the words it holds in the interface's language. The dialog opens
  // with what the core offers to split the diagram shown at (X2), so the
  // cuts kept are checked against it.
  const [exportingSvg, setExportingSvg] = useState<ExportSplitOffer | null>(null);
  const openExportSvg = () => {
    if (!core || fileName === null) return;
    const none: ExportSplitOffer = { stem: '', cuts: [] };
    void core.exportSplitOffer(fileName).then(
      (offer) => setExportingSvg(offer ?? none),
      () => setExportingSvg(none),
    );
  };
  const { exportSvg: exportSvgWith } = doc;
  // The split of the diagram shown (X2) is kept per user and case, in this
  // browser's storage, never in the file (DX8): the case by its file's name
  // and its assurance case package, the diagram by the package shown.
  const casePackage = packages.find((item) => item.level === 1 && item.kind === 'AssuranceCasePackage')?.id ?? null;
  const splitKey = fileName === null ? null : caseKey(fileName, casePackage);
  // The words an exported file holds, in the interface's language: the core sends none.
  const exportWords = () => exportWordsOf(t);
  const exportSvg = (scope: ExportScope, look: ExportTheme, split: KeptSplit) => {
    setExportingSvg(null);
    // An architecture view is not split (CA9): the argument view's split is kept.
    if (splitKey !== null && !shownArchitecture) saveSplit(splitKey, viewKey(diagram?.package ?? null), split);
    void exportSvgWith({
      scope,
      theme: look,
      words: exportWords(),
      split: scope === 'shown' ? splitRequest(split, (n) => t('exportSplitFragment', { n })) : null,
    });
  };

  // File ▸ Export ▸ Interactive Diagram… (X3): what readers can see, then
  // the page the core makes with the viewer, which is built apart and loaded
  // only now (vite.config.ts, `viewer()`). File ▸ Export ▸ Diagram for a
  // Website… (X5) asks the same, and makes the website kit with the viewer
  // as a module and the README in the interface's words.
  const [exportingPage, setExportingPage] = useState<'page' | 'kit' | null>(null);
  const { exportPage: exportPageWith } = doc;
  const exportPage = (reading: PageReading, kit: boolean) => {
    setExportingPage(null);
    // What readers can see is kept as chosen (X4), and asked of the core as the case allows.
    saveReading(reading);
    void exportPageWith({ words: exportWords(), reading: readingAsked(reading, argumentPackages), kit: kit ? { readme: kitReadme(language), unopened: kitUnopened(t) } : null }, async () => {
      const { script, style } = kit ? await import('virtual:af-viewer-kit') : await import('virtual:af-viewer');
      return { script, style };
    });
  };
  return {
    exportingSvg,
    setExportingSvg,
    openExportSvg,
    splitKey,
    exportSvg,
    exportingPage,
    setExportingPage,
    exportPage,
  };
}
