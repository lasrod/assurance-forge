// What is written beside the case: the review as Markdown, the findings, the
// claims and evidence, and the diagram.
import { useCallback } from 'react';
import type { SaveResult, SvgExport, PageExport, ExportViewer, Core } from '../core/Core';
import { StartError } from '../core/start';
import type { Edits } from './edits';

interface Exporting extends Pick<Edits, 'coreRef' | 'latest' | 'setState'> {
  fileName: string | null;
  /** The case's revision with the edits applied, drawn or not; null while nothing is open. */
  revisionApplied: () => number | null;
}

export function useExportCommands({ coreRef, latest, setState, fileName, revisionApplied }: Exporting) {
  /** File ▸ Export Review as Markdown… (RR10): `text`, which the page made. */
  const saveReviewMarkdown = useCallback(
    async (text: string): Promise<void> => {
      const on = coreRef.current;
      const revision = revisionApplied();
      if (!on || fileName === null || revision === null) return;
      let result: SaveResult;
      try {
        result = await on.saveReviewMarkdown(fileName, revision, text);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'reviewSaveRefused', code: result.code });
      else setState({ kind: 'reviewSaved', name: result.name, downloaded: on.saveReviewAs === null, markdown: true });
    },
    [coreRef, fileName, revisionApplied, setState],
  );
  /** Export Findings… (CR9 of the challenge round): `text`, made of what the Review tab lists, saved or downloaded. */
  const saveFindings = useCallback(
    async (text: string, format: 'md' | 'csv'): Promise<void> => {
      const on = coreRef.current;
      const revision = revisionApplied();
      if (!on || fileName === null || revision === null) return;
      let result: SaveResult;
      try {
        result = await on.saveFindings(fileName, revision, text, format);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'findingsExportRefused', code: result.code });
      else setState({ kind: 'findingsExported', name: result.name, downloaded: on.saveReviewAs === null });
    },
    [coreRef, fileName, revisionApplied, setState],
  );
  /** Export as CSV… of the Claims and evidence tab (CA-5, #1330): `text`, the register as the tab shows it, saved or downloaded. */
  const saveClaimsEvidence = useCallback(
    async (text: string): Promise<void> => {
      const on = coreRef.current;
      const revision = revisionApplied();
      if (!on || fileName === null || revision === null) return;
      let result: SaveResult;
      try {
        result = await on.saveClaimsEvidence(fileName, revision, text);
      } catch {
        result = { result: 'refused', code: 'AF-SAVE-007' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'cseExportRefused', code: result.code });
      else setState({ kind: 'cseExported', name: result.name, downloaded: on.saveReviewAs === null });
    },
    [coreRef, fileName, revisionApplied, setState],
  );
  /** An export the core makes, saved or downloaded by `make`, said in the status bar as what it is (`as`). */
  const exported = useCallback(
    async (make: (on: Core, file: string) => Promise<SaveResult>, as: 'picture' | 'page' | 'kit' = 'picture'): Promise<void> => {
      const on = coreRef.current;
      if (!on || fileName === null) return;
      let result: SaveResult;
      try {
        result = await make(on, fileName);
      } catch (error) {
        // Wanting the Japanese faces, which could not be fetched (#1124):
        // said so, as nothing else went wrong; the diagram shown stays.
        if (error instanceof StartError) {
          setState({ kind: 'fontsFailed', open: false });
          return;
        }
        result = { result: 'refused', code: 'AF-EXPORT-005' };
      }
      if (result.result === 'cancelled') return;
      if (result.result === 'refused') setState({ kind: 'svgExportRefused', code: result.code });
      else setState({ kind: 'svgExported', name: result.name, downloaded: on.saveAs === null, as });
    },
    [coreRef, fileName, setState],
  );
  /** File ▸ Export ▸ Diagram as SVG… (X1): the file the core makes for `request`. */
  const exportSvg = useCallback(
    (request: Omit<SvgExport, 'file'>) => exported((on, file) => on.exportSvg({ ...request, file })),
    [exported],
  );
  /**
   * File ▸ Export ▸ Interactive Diagram… (X3): the page the core makes for
   * `request`, with the viewer `viewer` loads; one that did not load is
   * refused as the export module is (AF-EXPORT-007). A file opened while
   * the viewer loads ends the export, which would write that file's case
   * under the name of the one asked for.
   */
  const exportPage = useCallback(
    (request: Omit<PageExport, 'file' | 'viewer'>, viewer: () => Promise<ExportViewer>) =>
      exported(async (on, file): Promise<SaveResult> => {
        const asked = latest.current;
        let loaded: ExportViewer;
        try {
          loaded = await viewer();
        } catch {
          return { result: 'refused', code: 'AF-EXPORT-007' };
        }
        if (latest.current !== asked || coreRef.current !== on) return { result: 'cancelled' };
        return on.exportPage({ ...request, viewer: loaded, file });
      }, request.kit ? 'kit' : 'page'),
    [coreRef, exported, latest],
  );
  return {
    saveReviewMarkdown,
    saveFindings,
    saveClaimsEvidence,
    exportSvg,
    exportPage,
  };
}
