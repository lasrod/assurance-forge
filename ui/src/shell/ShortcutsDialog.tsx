import { useId } from 'react';
import { CANVAS_KEYS, shownKeys, type CanvasCommand } from '../canvas/keys';
import { Button, Dialog, PropertyGrid, PropertyRow } from '../design';
import type { MessageKey } from '../i18n/messages';
import { applyShortcut, isMac, newCaseShortcut, openShortcut, redoShortcut, saveAsShortcut, saveShortcut, undoShortcut } from './shortcuts';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What each of the canvas's keys does, in words: one for each command, so a new one cannot be left out. */
const CANVAS_WORDS: Record<CanvasCommand, MessageKey> = {
  next: 'keysNext',
  previous: 'keysPrevious',
  child: 'keysChild',
  parent: 'keysParent',
  first: 'keysFirst',
  last: 'keysLast',
  line: 'keysLine',
  node: 'keysNode',
  details: 'keysDetails',
  zoomIn: 'zoomIn',
  zoomOut: 'zoomOut',
  fit: 'fit',
  fitSelection: 'keysFitSelection',
  actualSize: 'keysActualSize',
  clear: 'keysClear',
  menu: 'keysMenu',
  remove: 'keysRemove',
};

/** One row: what the keys do, and the keys, any of which does it. */
interface Row {
  id: string;
  words: string;
  keys: readonly string[];
}

/**
 * Help ▸ Keyboard Shortcuts… (#1453, MB7): the keys of the diagram, from the
 * table the canvas itself answers by (`canvas/keys.ts`), the application's
 * and those of a text being written. `desktop` lists New Case's, which a
 * browser keeps for a window of its own.
 */
export function ShortcutsDialog({ open, t, desktop, mac = isMac(), onClose }: { open: boolean; t: T; desktop: boolean; mac?: boolean; onClose: () => void }) {
  const id = useId();
  const canvas: Row[] = CANVAS_KEYS.map(({ does }) => ({ id: does, words: t(CANVAS_WORDS[does]), keys: shownKeys(does, mac) }));
  // Typing is no one key: said after the keys that walk the diagram.
  canvas.splice(canvas.findIndex((row) => row.id === 'last') + 1, 0, { id: 'typing', words: t('keysTyping'), keys: [t('keysLetters')] });
  // The menus' own names, without the dots of those that ask something.
  const named = (key: MessageKey) => t(key).replace(/…$/, '');
  const application: Row[] = [
    ...(desktop ? [{ id: 'new', words: named('newCaseMenu'), keys: [newCaseShortcut(mac)] }] : []),
    { id: 'open', words: named('open'), keys: [openShortcut(mac)] },
    { id: 'save', words: named('save'), keys: [saveShortcut(mac)] },
    { id: 'saveAs', words: named('saveAs'), keys: [saveAsShortcut(mac)] },
    { id: 'undo', words: named('undo'), keys: [undoShortcut(mac)] },
    { id: 'redo', words: named('redo'), keys: [redoShortcut(mac)] },
    { id: 'menuBar', words: t('keysMenuBar'), keys: ['F10'] },
  ];
  const writing: Row[] = [
    { id: 'apply', words: t('keysApply'), keys: ['Enter'] },
    { id: 'applyLong', words: t('keysApplyLong'), keys: [applyShortcut(mac)] },
    { id: 'cancel', words: t('keysCancel'), keys: ['Esc'] },
  ];
  const groups: { id: string; title: string; rows: Row[] }[] = [
    { id: 'canvas', title: t('keysCanvas'), rows: canvas },
    { id: 'application', title: t('keysApplication'), rows: application },
    { id: 'writing', title: t('keysWriting'), rows: writing },
  ];
  return (
    <Dialog
      title={t('keysTitle')}
      className="af-shortcuts-dialog"
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => (
        <Button variant="primary" onClick={close}>
          {t('close')}
        </Button>
      )}
    >
      <div className="af-shortcuts" data-testid="shortcuts">
        {groups.map((group) => (
          <section key={group.id} aria-labelledby={`${id}-${group.id}`} data-group={group.id}>
            <h3 id={`${id}-${group.id}`} className="af-shortcuts-heading">
              {group.title}
            </h3>
            <PropertyGrid data-values="text">
              {group.rows.map((row) => (
                <PropertyRow key={row.id} label={row.words} value={row.keys.join(` ${t('keysOr')} `)} data-does={row.id} />
              ))}
            </PropertyGrid>
          </section>
        ))}
      </div>
    </Dialog>
  );
}
