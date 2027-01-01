// File ▸ Import GSN Metamodel File… (GF-2, GM5): what is asked of the file,
// and the case made of it.

import { useCallback, useEffect, useRef, useState } from 'react';
import { importName, type ImportAsk } from './ImportDialog';
import type { CaseDocument } from '../document/useDocument';

export function useImport({
  core,
  fileName,
  guard,
  linkedGate,
  doc,
}: Pick<CaseDocument, 'fileName'> & {
  core: CaseDocument['core'];
  guard: (then: () => void) => void;
  linkedGate: (then: () => void) => void;
  doc: Pick<CaseDocument, 'importGsnMetamodel'>;
}) {
  // File ▸ Import GSN Metamodel File… (GF-2, GM5): the review held on the
  // file read-only is asked about first, as an open asks, since the case
  // opens in its place. Nothing is decided: the dialog lists what refuses
  // the file, or its choices and away contexts as each is carried, and is
  // skipped when it has nothing to list. In the browser, the files the
  // file cites are named before the download, as before a first save (SF8).
  const [importAsk, setImportAsk] = useState<ImportAsk | null>(null);
  const importing = useRef(false);
  // The focus goes to the diagram, where the case imported or the element
  // shown now is (WCAG 2.4.3); closed otherwise, the dialog gives it back as
  // every one does (design/returnFocus.ts).
  // Wait for React to commit the new diagram. A frame queued when the
  // import answers can still find the old case and the confirmation dialog.
  // An import without a dialog needs the same handoff.
  const [focusRequest, setFocusRequest] = useState(0);
  const importFocusDiagram = useCallback(() => setFocusRequest((request) => request + 1), []);
  useEffect(() => {
    if (!focusRequest) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const frame = requestAnimationFrame(() => {
      timer = setTimeout(() => {
        if (!document.activeElement?.closest('[role="dialog"], [role="alertdialog"]')) document.querySelector<HTMLElement>('.af-canvas-host')?.focus();
      }, 0);
    });
    return () => {
      cancelAnimationFrame(frame);
      clearTimeout(timer);
    };
  }, [focusRequest]);
  const { importGsnMetamodel: importWith } = doc;
  const runImport = useCallback(
    (source: string, listed: ImportAsk['listed']) =>
      linkedGate(() => {
        if (importing.current) return;
        importing.current = true;
        setImportAsk((ask) => (ask ? { ...ask, busy: true } : ask));
        importWith(source, importName(source))
          .then(
            (outcome) => {
              if (outcome === 'imported') {
                importFocusDiagram();
                setImportAsk(null);
              }
              else if (outcome === 'cancelled') setImportAsk((ask) => (ask ? { ...ask, busy: false } : ask));
              // What the file itself refuses (AF-IMPORT-001 to 008) refuses it
              // again at every press: Close alone is offered. What the place
              // chosen refuses (AF-IMPORT-009, 010, a save's code) can be
              // chosen otherwise: Import stays.
              else if (outcome.every((refusal) => /^AF-IMPORT-00[1-8]$/.test(refusal.code))) setImportAsk({ source, listed, refused: outcome, after: null, busy: false });
              else setImportAsk({ source, listed, refused: [], after: outcome, busy: false });
            },
            // The shell failed: the case written, if it was, did not open.
            () => setImportAsk({ source, listed, refused: [], after: [{ code: 'AF-SAVE-007', element: '', detail: null }], busy: false }),
          )
          .finally(() => {
            importing.current = false;
          });
      }),
    [importFocusDiagram, importWith, linkedGate],
  );
  const startImport = useCallback(() => {
    if (!core || fileName === null) return;
    const source = fileName;
    guard(() => {
      core.importQuestions().then(
        (asked) => {
          if (asked.result === 'refused') setImportAsk({ source, listed: [], refused: [{ code: asked.code, element: '', detail: null }], after: null, busy: false });
          else if (asked.refused.length === 0 && asked.listed.length === 0) runImport(source, []);
          else setImportAsk({ source, listed: asked.listed, refused: asked.refused, after: null, busy: false });
        },
        () => setImportAsk({ source, listed: [], refused: [{ code: 'AF-SAVE-007', element: '', detail: null }], after: null, busy: false }),
      );
    });
  }, [core, fileName, guard, runImport]);
  return {
    importAsk,
    setImportAsk,
    importFocusDiagram,
    runImport,
    startImport,
  };
}
