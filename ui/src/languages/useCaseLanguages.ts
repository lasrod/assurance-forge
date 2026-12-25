// The case's languages as the user chooses them: its second language (#1322),
// the one its texts are shown in, in every panel (#1454, #1570), and the language of
// its texts that have none (#1195, #1307).

import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { useViewport } from '../canvas/useViewport';
import type { EditLanguages } from '../core/Core';
import { refusalText } from '../diagram/addMenu';
import { FIRST_FIELD } from '../properties/ElementProperties';
import type { UntaggedAsk } from './UntaggedDialog';
import { secondRefusal, undoOf as secondUndoOf, type SecondRefusal } from './secondLanguage';
import { secondField } from '../properties/fieldFocus';
import type { MessageKey } from '../i18n/messages';
import type { CaseDocument } from '../document/useDocument';
import { sideOf, tagOf, type LanguageSide, type LanguageView } from './languageView';
import { UNTAGGED_UNCHANGED } from './languages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Tells the core which language the case is read in (#1690): once for each
 * file, which makes it a choice a change of the interface's language leaves;
 * whenever another is wanted than it was last told, as the case may not have
 * been read in that yet, or could not be; and whenever it reads another, as
 * after a copy restored. Not while another file is opening, `busy`, which it
 * would be told of instead: the case still open after that is told then.
 */
export function useToldLanguage({ wanted, reads, opened, busy, tell }: { wanted: string | null; reads: string | undefined; opened: number; busy: boolean; tell: (language: string) => void }) {
  const told = useRef<{ file: number; language: string } | null>(null);
  useEffect(() => {
    if (busy || wanted === null) return;
    if (told.current?.file === opened && told.current.language === wanted && reads === wanted) return;
    told.current = { file: opened, language: wanted };
    tell(wanted);
  }, [wanted, reads, opened, busy, tell]);
}

export function useCaseLanguages({
  core,
  opened,
  selected,
  shownRevision,
  proposalOpen,
  editLanguages,
  takeEditLanguages,
  languagesOf,
  keepPlace,
  followEdit,
  t,
  doc,
}: Pick<CaseDocument, 'opened'> & {
  core: CaseDocument['core'];
  selected: string | null;
  shownRevision: number | null;
  proposalOpen: string | null;
  editLanguages: EditLanguages | null;
  takeEditLanguages: (next: EditLanguages) => void;
  /** The file `editLanguages` was last answered for, as `opened` counts them. */
  languagesOf: number | null;
  /** Keeps the view in place as the diagram is laid out in the other language. */
  keepPlace: ReturnType<typeof useViewport>['keepPlace'];
  followEdit: ReturnType<typeof useViewport>['followEdit'];
  t: T;
  doc: Pick<CaseDocument, 'sayNews' | 'tagUntagged' | 'readIn' | 'opening'>;
}) {
  // The language switch (#1454): it starts once for each file, on the
  // language the core reads it in (`Core.readIn`). After that a change of the interface's
  // language, an edit, an undo or a proposal never moves it.
  const [edited, setEdited] = useState<{ file: number; side: LanguageSide } | null>(null);
  useLayoutEffect(() => {
    if (!editLanguages || languagesOf !== opened) return;
    setEdited((now) => {
      if (now?.file !== opened) return { file: opened, side: sideOf(editLanguages.reads, editLanguages) ?? 'english' };
      // The second language is gone: English is what is left.
      return now.side === 'second' && editLanguages.second === null ? { file: opened, side: 'english' } : now;
    });
  }, [editLanguages, languagesOf, opened]);
  const languageOn: LanguageSide = edited?.file === opened ? edited.side : 'english';
  const chooseLanguage = useCallback((side: LanguageSide) => setEdited({ file: opened, side }), [opened]);
  // The core reads the case in it (#1690), and so the diagram, the Navigator
  // and all else that quotes it follow.
  const { readIn } = doc;
  const inPlace = useRef(keepPlace);
  inPlace.current = keepPlace;
  const wanted = editLanguages && languagesOf === opened && edited?.file === opened ? tagOf(edited.side, editLanguages) : null;
  const tell = useCallback((language: string) => void readIn(language, (before, next) => inPlace.current(before, next)), [readIn]);
  useToldLanguage({ wanted, reads: editLanguages?.reads, opened, busy: doc.opening !== null, tell });
  const [replacing, setReplacing] = useState<string | null>(null);
  const languageView = useMemo<LanguageView>(
    () => ({ on: languageOn, choose: chooseLanguage, replacing, replace: setReplacing }),
    [languageOn, chooseLanguage, replacing],
  );
  // File ▸ Second language… (#1322): the case's languages it opened on, and
  // the choice last made, said at its field with Undo until dismissed.
  const [secondAsk, setSecondAsk] = useState<EditLanguages | null>(null);
  const [secondChosen, setSecondChosen] = useState<{ language: string; at: number; before: EditLanguages } | null>(null);
  useEffect(() => {
    setSecondAsk(null);
    setSecondChosen(null);
  }, [opened]);
  // Said at the field of the node it was chosen at, until the next edit: once
  // a text is written in it, the file holds it and Undo could not take it back.
  useEffect(() => setSecondChosen(null), [selected, shownRevision]);
  // Chosen, the focus goes to the new language's field (#1322), after the
  // dialog has given it back to what opened it, which a menu's item has
  // handed on to the menu bar.
  useEffect(() => {
    if (!secondChosen) return;
    let frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => secondField()?.focus());
    });
    return () => cancelAnimationFrame(frame);
  }, [secondChosen]);
  const startSecond = () => {
    if (editLanguages) setSecondAsk(editLanguages);
  };
  const secondDone = async (asked: string | null): Promise<SecondRefusal | null> => {
    // Not asked, nothing is chosen: the dialog stays, and may try again.
    if (!core || !secondAsk) throw new Error('second language: no case open');
    const before = secondAsk;
    const answer = await core.chooseSecondLanguage(asked);
    const refused = secondRefusal(answer);
    if (refused !== null || answer.result !== 'chosen') return refused;
    // The new language's field is drawn before the dialog closes, so the
    // focus goes straight to it rather than by what opened the dialog.
    flushSync(() => {
      takeEditLanguages(answer.languages);
      chooseLanguage(answer.languages.second === null ? 'english' : 'second');
    });
    setSecondAsk(null);
    // A language new to the case is said by the popup at its field, and the
    // status bar shows it, silent. English alone, the one it had, or one with
    // no field seen (nothing selected, the panel or its section closed, an
    // element read only) the status bar says: the menu alone would seem to
    // have done nothing (#1482).
    const second = answer.languages.second;
    const atField = second !== null && second !== before.second && secondField() !== null;
    setSecondChosen(atField ? { language: second, at: Date.now(), before } : null);
    doc.sayNews({ kind: 'secondLanguage', language: second, atField });
    return null;
  };
  const secondUndo = async () => {
    const chosen = secondChosen;
    setSecondChosen(null);
    if (!core || !chosen) return;
    const undo = secondUndoOf(chosen.before);
    const answer = undo === 'clear' ? await core.clearSecondLanguage() : await core.chooseSecondLanguage(undo.choose);
    if (answer.result !== 'chosen') return;
    flushSync(() => takeEditLanguages(answer.languages));
    doc.sayNews({ kind: 'secondLanguage', language: answer.languages.second, atField: false });
    // The field the popup gave the focus back to has gone with the choice:
    // it goes to the second language there was before, or the first's field.
    requestAnimationFrame(() => (secondField() ?? document.querySelector<HTMLElement>(`[data-testid="${FIRST_FIELD}"]`))?.focus());
  };
  // The repair of AF-LANG-001 (#1307): the case's texts with no language
  // tagged with the language the person chooses (#1195, W92), in the dialog
  // Edit ▸ Set language of untagged texts… had. Opened on the count asked as
  // it opens, which it shows; nothing is tagged until a language is chosen.
  const [untaggedAsk, setUntaggedAsk] = useState<UntaggedAsk | null>(null);
  // Whether a proposal is shown now, read after the count is awaited.
  const proposalShown = useRef(false);
  proposalShown.current = proposalOpen !== null;
  const startUntagged = async (): Promise<void> => {
    // Not while a proposal is shown, whose repair says so (#1195).
    if (!core || !editLanguages || proposalShown.current) return;
    const languages = editLanguages;
    const untagged = await core.untaggedTexts(null);
    // Nor when one was opened while the texts were counted.
    if (proposalShown.current) return;
    // Opened even on none left (a list older than the case): the dialog then says there is nothing to tag, never a button that does nothing.
    if (untagged) setUntaggedAsk({ languages, untagged });
  };
  const untaggedCount = useCallback(async (asked: string) => (core ? core.untaggedTexts(asked) : null), [core]);
  const untaggedDone = async (asked: string, revision: number, count: number): Promise<string | null> => {
    const code = await doc.tagUntagged(asked, revision, count, (before, next) => followEdit(before, next, null, null));
    if (code === null) {
      setUntaggedAsk(null);
      return null;
    }
    if (code === UNTAGGED_UNCHANGED) return t('untaggedUnchanged');
    return code ? refusalText(code, null, t) : t('editRefused', { reason: '' });
  };
  // Asked of the file that was open: another's texts are counted again.
  useEffect(() => setUntaggedAsk(null), [opened]);
  // Nor while a proposal is shown: one opened closes the dialog.
  useEffect(() => {
    if (proposalOpen !== null) setUntaggedAsk(null);
  }, [proposalOpen]);
  return {
    languageView,
    secondAsk,
    setSecondAsk,
    secondChosen,
    setSecondChosen,
    startSecond,
    secondDone,
    secondUndo,
    untaggedAsk,
    setUntaggedAsk,
    startUntagged,
    untaggedCount,
    untaggedDone,
  };
}
