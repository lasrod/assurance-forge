import { useLayoutEffect, useRef, useState, type DragEvent } from 'react';
import { Button, Dialog, HelpTip } from '../design';
import type { LinkedFile } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The name of the file an `href`'s document part names: its last segment,
 * its percent-escapes decoded (`modules/steering%20v2.sacm` names
 * `steering v2.sacm`). The browser matches a file the user picks by it
 * (SF2 of docs/roadmap/modular-files.md).
 */
export function linkedFileName(document: string): string {
  // As the desktop finds it (`af_api::linked_path`): the query left out,
  // split as written, then the last segment decoded once.
  const path = document.split('?')[0] ?? '';
  const last = path.split(/[/\\]/).filter((segment) => segment !== '' && segment !== '.').pop() ?? path;
  try {
    return decodeURIComponent(last);
  } catch {
    return last;
  }
}

/**
 * Whether the document part `document` names the case's own file, `caseName`
 * (#970): a single segment of that name, beside the case. The browser
 * knows no folders, so only that form is caught; the desktop and af-mcp
 * compare the paths resolved.
 */
export function linkedIsOwnFile(document: string, caseName: string | null): boolean {
  if (caseName === null) return false;
  const path = document.split('?')[0] ?? '';
  const segments = path.split(/[/\\]/).filter((segment) => segment !== '' && segment !== '.');
  return segments.length === 1 && linkedFileName(document) === caseName;
}

/** A row's state, in words: read (and changed since the review or the recovery copy recorded it), not read, or not read and why. */
export function linkedState(file: LinkedFile, t: T): string {
  if (file.state === 'read') return t(file.changed ? 'linkedReadChanged' : 'linkedRead');
  if (file.state === 'unread') return t('linkedUnread');
  return t('linkedFailed', { reason: linkedReason(file, t) });
}

/** Why a file was not read, from its `AF-LINKED-*` code, with the reader's own beneath it. */
export function linkedReason(file: Pick<LinkedFile, 'code' | 'cause'>, t: T): string {
  const code = file.code ?? '';
  return code.startsWith('AF-LINKED-') ? t(code as MessageKey, { cause: file.cause ?? '' }) : code;
}

/** Whether the user may ask for a file again: any but one the core never reads (AF-LINKED-004). */
export function linkedAskable(file: LinkedFile): boolean {
  return file.state !== 'read' && file.code !== 'AF-LINKED-004';
}

/**
 * The files the open case cites by `href`, each read only when the user
 * chooses (SF1 b, SF2 of docs/roadmap/modular-files.md): in the desktop,
 * Read takes it from the path shown, beside the case; in the browser, and
 * for a case with no folder, the user picks the file or drops it on its row,
 * and only a file of the name the case cites is read. Nothing is read
 * without that choice, and nothing is remembered to the next opening.
 */
export function LinkedFilesDialog({
  files,
  t,
  reads,
  onRead,
  onPick,
  onClose,
}: {
  /** The files listed, or null when the dialog is closed. */
  files: LinkedFile[] | null;
  t: T;
  /** Whether the shell reads a file from the case's folder (the desktop). */
  reads: boolean;
  onRead: (document: string) => void;
  onPick: (document: string, file: File) => void;
  onClose: () => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  const [picking, setPicking] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);
  // A file's button goes once the file is read, and the focus with it
  // (WCAG 2.4.3, #1257): it goes on to the next file still to be read, round
  // to the first, else to Close. Before DATUM's own rescue, which takes the
  // dialog's first control; not when the focus is on something still there.
  const list = useRef<HTMLUListElement>(null);
  const askable = useRef<string[]>([]);
  const lastAt = useRef<string | null>(null);
  useLayoutEffect(() => {
    const before = askable.current;
    const now = (files ?? []).filter(linkedAskable).map((file) => file.document);
    askable.current = now;
    // The row the person was in, where several are read at once.
    const was = before.indexOf(lastAt.current ?? '');
    const gone = was >= 0 && !now.includes(before[was]) ? was : before.findIndex((document) => !now.includes(document));
    const dialog = list.current?.closest('[role="dialog"]');
    const at = document.activeElement;
    if (gone < 0 || !files || !dialog || (at !== null && at !== document.body && at !== dialog)) return;
    const next = [...before.slice(gone + 1), ...before.slice(0, gone)].find((document) => now.includes(document));
    const row = [...(list.current?.children ?? [])].find((each) => next !== undefined && each.getAttribute('data-document') === next);
    (row ?? dialog).querySelector<HTMLElement>(row ? 'button' : '[data-testid="linked-close"]')?.focus();
  }, [files]);
  const drop = (document: string) => (event: DragEvent) => {
    event.preventDefault();
    // A file dropped here is for this row, not an open of a case.
    event.stopPropagation();
    setOver(null);
    const file = event.dataTransfer.files[0];
    if (file) onPick(document, file);
  };
  return (
    <Dialog
      title={t('linkedTitle')}
      toggletip={<HelpTip label={t('linkedAbout')} text={t('linkedTip')} data-testid="linked-tip" />}
      open={files !== null}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => (
        <Button variant="primary" onClick={close} data-testid="linked-close">
          {t('close')}
        </Button>
      )}
    >
      <input
        ref={input}
        type="file"
        accept=".sacm,.xmi,.xml"
        hidden
        data-testid="linked-file-input"
        onChange={(event) => {
          const file = event.target.files?.[0];
          event.target.value = '';
          if (file && picking !== null) onPick(picking, file);
          setPicking(null);
        }}
      />
      {/* A drop anywhere here is never an open of a case (the workspace's). */}
      <ul
        ref={list}
        className="af-linked-files"
        data-testid="linked-files"
        onFocus={(event) => {
          lastAt.current = event.target.closest('[data-document]')?.getAttribute('data-document') ?? null;
        }}
        onDragOver={(event) => {
          event.preventDefault();
          event.stopPropagation();
        }}
        onDrop={(event) => {
          event.preventDefault();
          event.stopPropagation();
        }}
      >
        {(files ?? []).map((file) => {
          const name = linkedFileName(file.document);
          const fromFolder = reads && file.path !== null;
          return (
            <li
              key={file.document}
              className={over === file.document ? 'af-linked-file af-linked-file-over' : 'af-linked-file'}
              data-testid="linked-file"
              data-document={file.document}
              data-state={file.state}
              onDragOver={(event) => {
                if (fromFolder || !linkedAskable(file)) return;
                event.preventDefault();
                event.stopPropagation();
                setOver(file.document);
              }}
              onDragLeave={() => setOver(null)}
              onDrop={fromFolder || !linkedAskable(file) ? undefined : drop(file.document)}
            >
              <div className="af-linked-file-text">
                <span className="af-linked-file-name">{file.document}</span>
                {file.path && <span className="datum-meta af-linked-file-path">{file.path}</span>}
                <span className="datum-meta">
                  {t('linkedCitations', { count: file.citations })} · <span data-testid="linked-state">{linkedState(file, t)}</span>
                </span>
              </div>
              {linkedAskable(file) &&
                (fromFolder ? (
                  <Button aria-label={t('linkedReadLabel', { name: file.document })} onClick={() => onRead(file.document)} data-testid="linked-read">
                    {t('linkedReadAction')}
                  </Button>
                ) : (
                  <Button
                    aria-label={t('linkedChooseLabel', { name })}
                    onClick={() => {
                      setPicking(file.document);
                      input.current?.click();
                    }}
                    data-testid="linked-choose"
                  >
                    {t('linkedChoose')}
                  </Button>
                ))}
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
}

/**
 * Before the browser's first save of an opening, the files the case cites
 * by a path from its folder (SF8 of docs/roadmap/modular-files.md): the
 * browser knows no folders, so it rewrites nothing, and the user keeps them
 * where the references name them from the file saved, and confirms.
 */
export function LinkedSaveDialog({
  files,
  t,
  onSave,
  onCancel,
}: {
  /** The document parts cited by a relative reference, or null when closed. */
  files: string[] | null;
  t: T;
  onSave: () => void;
  onCancel: () => void;
}) {
  return (
    <Dialog
      title={t('linkedSaveTitle')}
      // Described by its sentence, not by the list of files under it (#1148).
      description={t('linkedSaveIntro')}
      open={files !== null}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" onClick={onSave} data-testid="linked-save-confirm">
            {t('linkedSaveConfirm')}
          </Button>
        </>
      )}
    >
      <ul className="af-linked-save" data-testid="linked-save-files">
        {(files ?? []).map((file) => (
          <li key={file} className="datum-mono">
            {file}
          </li>
        ))}
      </ul>
    </Dialog>
  );
}
