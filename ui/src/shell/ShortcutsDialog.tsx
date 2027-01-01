import { useId } from 'react';
import { historyShortcuts } from './useDiagramHistory';
import { CANVAS_KEYS, shownKeys, type CanvasCommand } from '../canvas/keys';
import { Button, Dialog, PropertyGrid, PropertyRow } from '../design';
import type { MessageKey } from '../i18n/messages';
import { applyShortcut, findNextShortcut, findPreviousShortcut, findShortcut, isMac, LANGUAGE_SHORTCUT, newCaseShortcut, openShortcut, redoShortcut, saveAsShortcut, saveShortcut, undoShortcut } from './shortcuts';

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

/** The diagram's keys in three groups, by what one looks for: a new command says which it is in. */
const CANVAS_GROUP: Record<CanvasCommand, 'moving' | 'selection' | 'zooming'> = {
  next: 'moving',
  previous: 'moving',
  child: 'moving',
  parent: 'moving',
  first: 'moving',
  last: 'moving',
  line: 'moving',
  node: 'moving',
  details: 'selection',
  menu: 'selection',
  remove: 'selection',
  clear: 'selection',
  zoomIn: 'zooming',
  zoomOut: 'zooming',
  fit: 'zooming',
  fitSelection: 'zooming',
  actualSize: 'zooming',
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
 * browser keeps for a window of its own, and Back's and Forward's, which it has; `savesAs` lists Save As's, where
 * the application has it, as the File menu does.
 */
export function ShortcutsDialog({ open, t, desktop, savesAs, mac = isMac(), onClose }: { open: boolean; t: T; desktop: boolean; savesAs: boolean; mac?: boolean; onClose: () => void }) {
  const id = useId();
  const canvas = (group: 'moving' | 'selection' | 'zooming'): Row[] =>
    CANVAS_KEYS.filter(({ does }) => CANVAS_GROUP[does] === group).map(({ does }) => ({ id: does, words: t(CANVAS_WORDS[does]), keys: shownKeys(does, mac) }));
  const moving = canvas('moving');
  // Typing is no one key: said after the keys that walk the diagram.
  moving.splice(moving.findIndex((row) => row.id === 'last') + 1, 0, { id: 'typing', words: t('keysTyping'), keys: [t('keysLetters')] });
  // The menus' own names, without the dots of those that ask something.
  const named = (key: MessageKey) => t(key).replace(/…$/, '');
  const application: Row[] = [
    ...(desktop ? [{ id: 'new', words: named('newCaseMenu'), keys: [newCaseShortcut(mac)] }] : []),
    { id: 'open', words: named('open'), keys: [openShortcut(mac)] },
    { id: 'save', words: named('save'), keys: [saveShortcut(mac)] },
    ...(savesAs ? [{ id: 'saveAs', words: named('saveAs'), keys: [saveAsShortcut(mac)] }] : []),
    { id: 'undo', words: named('undo'), keys: [undoShortcut(mac)] },
    { id: 'redo', words: named('redo'), keys: [redoShortcut(mac)] },
    { id: 'find', words: named('findMenu'), keys: [findShortcut(mac)] },
    { id: 'findNext', words: t('findNext'), keys: [findNextShortcut(mac)] },
    { id: 'findPrevious', words: t('findPrevious'), keys: [findPreviousShortcut(mac)] },
    // A browser has its own.
    ...(desktop ? historyShortcuts(mac).map((keys, at) => ({ id: at === 0 ? 'back' : 'forward', words: t(at === 0 ? 'keysBack' : 'keysForward'), keys: [keys] })) : []),
    { id: 'language', words: t('keysLanguage'), keys: [LANGUAGE_SHORTCUT] },
    { id: 'menuBar', words: t('keysMenuBar'), keys: ['F10'] },
    // A notice, and the message with Undo after a change, take no focus by themselves: DATUM's F6 reaches them.
    { id: 'notice', words: t('keysNotice'), keys: ['F6'] },
  ];
  const writing: Row[] = [
    { id: 'apply', words: t('keysApply'), keys: ['Enter'] },
    { id: 'applyLong', words: t('keysApplyLong'), keys: [applyShortcut(mac)] },
    { id: 'cancel', words: t('keysCancel'), keys: ['Esc'] },
  ];
  const reviewing: Row[] = [
    { id: 'acceptNext', words: t('proposalAcceptNext'), keys: [applyShortcut(mac)] },
    { id: 'confirmNext', words: t('reviewConfirmNext'), keys: [applyShortcut(mac)] },
  ];
  // Two columns where there is room: the diagram's, and the rest.
  const columns: { id: string; title: string; rows: Row[] }[][] = [
    [
      { id: 'moving', title: t('keysMoving'), rows: moving },
      { id: 'selection', title: t('keysSelection'), rows: canvas('selection') },
      { id: 'zooming', title: t('keysZooming'), rows: canvas('zooming') },
    ],
    [
      { id: 'application', title: t('keysApplication'), rows: application },
      { id: 'writing', title: t('keysWriting'), rows: writing },
      { id: 'reviewing', title: t('keysReviewing'), rows: reviewing },
    ],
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
        {columns.map((groups) => (
          <div key={groups[0]?.id} className="af-shortcuts-column">
            {groups.map((group) => (
              <section key={group.id} aria-labelledby={`${id}-${group.id}`} data-group={group.id}>
                <h3 id={`${id}-${group.id}`} className="datum-subheading">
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
        ))}
      </div>
    </Dialog>
  );
}
