// A node's further descriptions in Element Properties (#1364, decided by the
// maintainer on 17 December 2026; that none is added, on 1 January 2027,
// #2017): the descriptions after the first, whose text is the statement. A
// node has one description here; those a file from another tool holds are
// kept and shown under it, "Description 2", "Description 3" and on, each in
// its languages as the statement is (LG1 to LG7), never marked "Shown": the
// diagram draws the statement alone (T3), which each one's (?) says. Each is
// edited and removed as one edit and one undo step (W98, W99).
//
// The "⋯" on a description's first field removes it whole, with no
// confirmation (Undo brings it back); the focus goes to the one that took
// its place, else to the one before it, else to the statement.

import { useLayoutEffect, useRef, useState } from 'react';
import type { EditLanguages, ElementDetails, LangText, NodeKind } from '../core/Core';
import { HelpTip } from '../design';
import { textNamed } from './keptDraft';
import { TextInLanguages, typesOutside } from './LanguageFields';
import { languagesUnknown, primary } from '../languages/languages';
import { switched, useLanguageView } from '../languages/languageView';
import type { MessageKey } from '../i18n/messages';
import type { TextOutcome } from './textDraft';
import { applyShortcut } from '../shell/shortcuts';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The edits of a node's further descriptions, each answering what the core
 * made of it. A description is named by its `key`, its SACM id as the
 * details give it, which names it wherever the edits made meanwhile have
 * moved it; `place` is the number its label shows, for what is said.
 * `onMade` hears the revision an applied text made, for its field
 * (`TextProperty`).
 */
export interface FurtherDescriptionEdits {
  set: (id: string, about: NodeKind, key: string, place: number, text: string, language: string, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  remove: (id: string, about: NodeKind, key: string, place: number) => Promise<TextOutcome>;
}

/** The test id of the first field of the description labelled `place` (2 for the second). */
export function descriptionTestId(place: number): string {
  return `element-description-${place}`;
}

/** The test id of the statement's first field. */
const STATEMENT = 'element-statement';

/** No value marked "Shown": nothing of a further description is drawn (T3). */
function unshown(texts: LangText): LangText {
  return { ...texts, shown: null };
}

/**
 * The further descriptions of `details`, under its statement; nothing where
 * it has none. With `edits` absent, or a refusal of them (a choice, an away
 * element, a pattern's copy, a file open read only), each is read only.
 */
export function FurtherDescriptions({
  details,
  revision,
  languages,
  t,
  behind,
  edits,
}: {
  details: ElementDetails;
  /** The revision the details are of. */
  revision: number;
  languages: EditLanguages;
  t: T;
  /** Another element's details are being read: nothing new is typed. */
  behind: boolean;
  edits?: FurtherDescriptionEdits;
}) {
  const further = details.furtherDescriptions ?? [];
  // What names each, wherever it moves (its SACM id): its fields are keyed
  // by it, so what is typed in one never lands on another that an undo or
  // an edit has moved into its place, and its edits name it.
  const keys = details.furtherDescriptionKeys ?? [];
  const keyOf = (at: number) => keys[at] ?? '';
  // An older core gives no refusal field: nothing is offered that it lacks.
  const editable = !!edits && details.descriptionsRefusal === null;
  const count = further.length;
  // Where the focus goes once the description `gone` is no longer held.
  const [focusAfter, setFocusAfter] = useState<{ gone: string; to: string } | null>(null);
  const box = useRef<HTMLDivElement>(null);
  const held = keys.join(' ');
  useLayoutEffect(() => {
    if (focusAfter === null || held.split(' ').includes(focusAfter.gone)) return;
    setFocusAfter(null);
    // Not while the person types elsewhere by now (#1769).
    if (typesOutside(null)) return;
    const find = (id: string) => (box.current?.closest('.af-text-properties') ?? document).querySelector<HTMLElement>(`[data-testid="${id}"]`);
    (find(focusAfter.to) ?? find(`${focusAfter.to}-second`))?.focus();
  }, [focusAfter, held]);
  // The field in the language the switch is on (#1454); with no switch, the
  // one the interface's language is written in, where it is one of the two,
  // else the English one.
  const view = useLanguageView();
  const field = (id: string) => {
    const second = languages.second;
    if (view) return switched(languages) && view.on === 'second' ? `${id}-second` : id;
    return second !== null && !languagesUnknown(languages) && primary(languages.interface) === primary(second) ? `${id}-second` : id;
  };
  const label = (place: number) => t('propertyDescriptionN', { n: place });
  const hint = t('statementHint', { apply: applyShortcut() });
  const remove = async (at: number) => {
    if (behind || !edits) return;
    const gone = keyOf(at);
    const outcome = await edits.remove(details.id, details.kind, gone, at + 2);
    if (outcome !== 'applied') return;
    // The next one has its place now; after the last, the one before it.
    const to = at + 1 < count ? descriptionTestId(at + 2) : at > 0 ? descriptionTestId(at + 1) : STATEMENT;
    setFocusAfter({ gone, to: field(to) });
  };
  return (
    // Drawn with none too, without a box: what gives the focus on is here
    // when the last one goes.
    <div className={count === 0 ? undefined : 'af-further-descriptions'} hidden={count === 0} ref={box} data-testid={count === 0 ? undefined : 'element-descriptions'}>
      {further.map((texts, at) => (
        // Keyed by what names it.
        <div className="af-further-description" key={keyOf(at) || `d${at + 2}`}>
          <TextInLanguages
            label={label(at + 2)}
            texts={unshown(texts)}
            languages={languages}
            t={t}
            of={revision}
            what={editable ? textNamed('description', keyOf(at)) : null}
            waiting={behind}
            onCommit={(text, language, onMade) => (edits ? edits.set(details.id, details.kind, keyOf(at), at + 2, text, language, onMade) : Promise.resolve('unchanged'))}
            hint={editable ? hint : ''}
            help={<HelpTip label={t('furtherDescriptionAbout', { field: label(at + 2) })} text={t('furtherDescriptionTip')} data-testid="element-description-tip" />}
            multiline
            readOnly={!editable}
            removeMenu={
              editable
                ? {
                    label: t('descriptionMenu', { field: label(at + 2) }),
                    item: t('descriptionRemove', { n: at + 2 }),
                    onRemove: () => void remove(at),
                  }
                : undefined
            }
            data-testid={descriptionTestId(at + 2)}
          />
        </div>
      ))}
    </div>
  );
}
