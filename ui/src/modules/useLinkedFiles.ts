// The files a case cites by `href` (SF2 of docs/roadmap/modular-files.md), as
// the page holds them: which there are and whether each is read, and reading one
// from the case's folder or from a file the user picks.

import { useEffect, useState } from 'react';
import type { LinkedFile, LinkResult, Core } from '../core/Core';
import { linkedFileName, linkedIsOwnFile } from './LinkedFilesDialog';
import { CASE_BYTES_MAX, readCapped } from '../shell/fileCaps';
import type { CaseDocument } from '../document/useDocument';

export function useLinkedFiles(
  core: Core | null,
  { opened, diagram, fileName, doc }: Pick<CaseDocument, 'opened' | 'diagram' | 'fileName'> & { doc: Pick<CaseDocument, 'say' | 'relinked'> },
) {
  // The files the case cites by `href` (SF2 of docs/roadmap/modular-files.md):
  // listed again for each file opened, each revision, as an edit may cite
  // another, and each layout, as a Save As elsewhere forgets those read;
  // the dialog is open while `shown`.
  const [files, setFiles] = useState<LinkedFile[]>([]);
  const [shown, setShown] = useState(false);
  const at = diagram ? `${diagram.revision}:${diagram.layout}` : null;
  useEffect(() => {
    if (!core || at === null) {
      setFiles([]);
      return;
    }
    let current = true;
    core.linkedFiles().then(
      (cited) => {
        if (current) setFiles(cited);
      },
      () => undefined,
    );
    return () => {
      current = false;
    };
  }, [core, opened, at]);
  const unread = files.filter((file) => file.state === 'unread').length;
  const relisted = async () => {
    if (core) setFiles(await core.linkedFiles());
  };
  const answered = async (document: string, result: LinkResult) => {
    if (result.result === 'read') doc.say({ kind: 'linkedRead', document });
    else doc.say({ kind: 'linkedNotRead', document, code: result.code, cause: result.cause });
    // Its away elements read through to it now, or say why not (SF3).
    await Promise.all([relisted(), doc.relinked()]);
  };
  // The desktop reads it from the case's folder, the path the row shows.
  const read = (document: string) => {
    const readFile = core?.readLinkedFile;
    if (!readFile) return;
    void readFile(document).then((result) => answered(document, result));
  };
  // A file picked or dropped: only one of the name the case cites (SF2),
  // read whole up to a case's cap.
  const pick = (document: string, file: File) => {
    if (!core) return;
    if (file.name !== linkedFileName(document)) {
      doc.say({ kind: 'linkedWrongName', document, chosen: file.name });
      return;
    }
    // The case's own file is never read beside it as another (#970).
    if (linkedIsOwnFile(document, fileName)) {
      void core.linkFailed(document, 'AF-LINKED-008').then(() => answered(document, { result: 'refused', code: 'AF-LINKED-008', cause: null }));
      return;
    }
    // Too large or unreadable: recorded, so the row says why (AF-LINKED-003).
    const unreadable = () =>
      core.linkFailed(document, 'AF-LINKED-003').then(() => answered(document, { result: 'refused', code: 'AF-LINKED-003', cause: null }));
    void readCapped(file, CASE_BYTES_MAX).then(
      (read) => (read.kind === 'bytes' ? core.linkFile(document, read.bytes).then((result) => answered(document, result)) : unreadable()),
      unreadable,
    );
  };
  return { files, unread, shown, show: () => setShown(true), close: () => setShown(false), read, pick };
}
