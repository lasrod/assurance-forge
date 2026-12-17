// A node's further descriptions in Element Properties (#1364, decided by the
// maintainer on 17 December 2026): the descriptions after the first, whose
// text is the statement. The diagram draws the statement alone (T3); these
// are shown here only, under it, "Description 2", "Description 3" and on,
// each in its languages as the statement is (LG1 to LG7), never marked
// "Shown". Each is added, edited and removed as one edit and one undo step
// (W97 to W99).
//
// "Add a description" puts an empty set in its place, its fields this
// component's own until a text is applied in one: that adds the
// description, which takes the set's place, its draft and focus kept. Left
// with every field empty, or Escape there, the set goes and nothing was
// made. The "⋯" on a description's first field removes it whole, with no
// confirmation (Undo brings it back); the focus goes to the next one, or to
// the add button.

import { useEffect, useLayoutEffect, useRef, useState, type FocusEvent, type KeyboardEvent } from 'react';
import type { EditLanguages, ElementDetails, LangText, NodeKind } from './core/Core';
import { Button, HelpTip } from './design';
import { TextInLanguages } from './LanguageFields';
import { languagesUnknown, primary } from './languages';
import type { MessageKey } from './i18n/messages';
import type { TextOutcome } from './textDraft';
import { applyShortcut } from './shortcuts';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The edits of a node's further descriptions, each answering what the core
 * made of it. `index` is the description's place among the node's, 1 for
 * the second; `place` the number its label shows, `index + 1`; `held` how
 * many further descriptions the node had where the place was read, so an
 * edit that moved them meanwhile has the core refuse it (AF-EDIT-009)
 * rather than make it on another description. A set's `after` is the
 * answer of the add that makes the description it sets: it is sent at once,
 * among the edits a save waits for, and made once that add is; refused,
 * this text is added instead.
 */
export interface FurtherDescriptionEdits {
  add: (id: string, about: NodeKind, text: string, language: string, place: number) => Promise<TextOutcome>;
  set: (id: string, about: NodeKind, index: number, text: string, language: string, held: number, after?: Promise<TextOutcome>) => Promise<TextOutcome>;
  remove: (id: string, about: NodeKind, index: number, held: number) => Promise<TextOutcome>;
}

/** The test id of the first field of the description labelled `place` (2 for the second). */
export function descriptionTestId(place: number): string {
  return `element-description-${place}`;
}

export const ADD_DESCRIPTION = 'element-description-add';

/** No value marked "Shown": nothing of a further description is drawn (T3). */
function unshown(texts: LangText): LangText {
  return { ...texts, shown: null };
}

const EMPTY: LangText = { values: [], shown: null };

/**
 * The further descriptions of `details`, under its statement. With `edits`
 * absent, or a refusal of them (a choice, an away element, a pattern's
 * copy, a file open read only), each is shown read only and none is added.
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
  // an edit has moved into its place. An older core gives none: its place.
  const keyOf = (at: number) => details.furtherDescriptionKeys?.[at] ?? `at ${at + 1}`;
  // An older core gives no refusal field: nothing is offered that it lacks.
  const editable = !!edits && details.descriptionsRefusal === null;
  const count = further.length;
  const [pending, setPending] = useState(false);
  // The set's own key and the place its fields hold, which no description
  // has: one that takes its place on the page (an undo, a proposal
  // accepted) never inherits what is typed in it.
  const [setKey, setSetKey] = useState(0);
  // Where the focus goes once the details hold `count` descriptions.
  const [focusAfter, setFocusAfter] = useState<{ count: number; testId: string } | null>(null);
  const box = useRef<HTMLDivElement>(null);
  // The add the set has sent, its answer awaited, and how many further
  // descriptions there were when it was sent: another field of the set
  // applied before it is answered writes that description's language, not
  // another description.
  const adding = useRef<{ answer: Promise<TextOutcome>; count: number } | null>(null);
  // The description the set's own add made, the last, by what names it,
  // keyed as the set was, so its fields stay with their focus and draft
  // wherever it moves after.
  const [adopted, setAdopted] = useState<{ of: string; key: string } | null>(null);
  const newKey = `new${setKey}`;
  const made = pending && adding.current !== null && count === adding.current.count + 1;
  const kept = made ? { of: keyOf(count - 1), key: newKey } : adopted;
  const madeOf = made ? keyOf(count - 1) : null;
  useEffect(() => {
    if (madeOf === null) return;
    setAdopted({ of: madeOf, key: newKey });
    setPending(false);
    adding.current = null;
  }, [madeOf, newKey]);
  useLayoutEffect(() => {
    if (focusAfter === null || focusAfter.count !== count) return;
    const target = box.current?.querySelector<HTMLElement>(`[data-testid="${focusAfter.testId}"]`);
    if (target) {
      target.focus();
      setFocusAfter(null);
    }
  }, [focusAfter, count]);
  // The field the interface's language is written in, where it is one of
  // the two; else the English one.
  const firstField = (place: number) => {
    const second = languages.second;
    const id = descriptionTestId(place);
    return second !== null && !languagesUnknown(languages) && primary(languages.interface) === primary(second) ? `${id}-second` : id;
  };
  const label = (place: number) => t('propertyDescriptionN', { n: place });
  const hint = t('statementHint', { apply: applyShortcut() });
  const help = <HelpTip label={t('furtherDescriptionsAbout')} text={t('furtherDescriptionsTip')} data-testid="element-description-tip" />;

  if (!editable) {
    if (count === 0) return null;
    return (
      <div className="af-further-descriptions" data-testid="element-descriptions">
        {further.map((texts, at) => (
          <div className="af-further-description" key={`d${at + 1}`}>
            <TextInLanguages
              label={label(at + 2)}
              texts={unshown(texts)}
              languages={languages}
              t={t}
              onCommit={() => Promise.resolve('unchanged')}
              hint=""
              help={at === 0 ? help : undefined}
              multiline
              readOnly
              data-testid={descriptionTestId(at + 2)}
            />
          </div>
        ))}
      </div>
    );
  }

  // Every field of the set is empty: leaving it, or Escape, takes it away.
  const empty = (set: HTMLElement) => [...set.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('input, textarea')].every((field) => field.value.trim() === '');
  const leave = (event: FocusEvent<HTMLDivElement>) => {
    const set = event.currentTarget;
    if (event.relatedTarget instanceof Node && set.contains(event.relatedTarget)) return;
    // The window left, not the set: it is still there on coming back.
    if (event.relatedTarget === null && !document.hasFocus()) return;
    // Its menu opens in a layer of its own: the set is still in use.
    if (event.relatedTarget instanceof Element && event.relatedTarget.closest('[role="menu"]')) return;
    if (empty(set)) setPending(false);
  };
  const escape = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'Escape' || !empty(event.currentTarget)) return;
    setPending(false);
    setFocusAfter({ count, testId: ADD_DESCRIPTION });
  };
  const remove = async (index: number) => {
    if (behind) return;
    const outcome = await edits.remove(details.id, details.kind, index, count);
    if (outcome !== 'applied') return;
    // The next one now has its place; after the last, the add button.
    setFocusAfter({ count: count - 1, testId: index < count ? descriptionTestId(index + 1) : ADD_DESCRIPTION });
  };
  const place = count + 2;
  // A description follows the statement: with none, the core refuses one
  // (AF-EDIT-137), so it is not offered.
  const addable = details.statementTexts.values.length > 0;
  return (
    <div className="af-further-descriptions" ref={box} data-testid="element-descriptions">
      {/* One list, the set added last: it becomes the description its own
          add makes, under the set's key, its draft and focus kept. */}
      {[
        ...further.map((texts, at) => {
          const index = at + 1;
          const own = kept !== null && kept.of === keyOf(at) ? kept.key : `d ${keyOf(at)}`;
          return (
            // Keyed by what names it, the one the set made keyed as the set.
            <div className="af-further-description" key={own}>
              <TextInLanguages
                label={label(index + 1)}
                texts={unshown(texts)}
                languages={languages}
                t={t}
                of={revision}
                holds={`${details.id} description ${own}`}
                waiting={behind}
                onCommit={(text, language) => edits.set(details.id, details.kind, index, text, language, count)}
                hint={hint}
                help={at === 0 ? help : undefined}
                multiline
                removeMenu={{
                  label: t('descriptionMenu', { field: label(index + 1) }),
                  item: t('descriptionRemove', { n: index + 1 }),
                  onRemove: () => void remove(index),
                }}
                data-testid={descriptionTestId(index + 1)}
              />
            </div>
          );
        }),
        pending && !made && (
          <div className="af-further-description" key={newKey} onBlur={leave} onKeyDown={escape} data-testid="element-description-new">
            <TextInLanguages
              label={label(place)}
              texts={EMPTY}
              languages={languages}
              t={t}
              of={revision}
              holds={`${details.id} description ${newKey}`}
              waiting={behind}
              onCommit={(text, language) => {
                if (text.trim() === '') return Promise.resolve('unchanged');
                const sent = adding.current;
                if (sent) {
                  // The description the add makes is the last, after those
                  // there were when it was sent: set there once it is made,
                  // sent now, so a save waits for it.
                  const at = sent.count + 1;
                  return edits.set(details.id, details.kind, at, text, language, at, sent.answer);
                }
                const add = edits.add(details.id, details.kind, text, language, place);
                const mine = { answer: add, count };
                adding.current = mine;
                // Refused, the set stays the user's, its add not on its way.
                void add.then((outcome) => {
                  if (outcome !== 'applied' && adding.current === mine) adding.current = null;
                });
                return add;
              }}
              hint={hint}
              help={count === 0 ? help : undefined}
              multiline
              // As a description's, so the set is the same fields once added;
              // here it takes the set away, nothing having been made.
              removeMenu={{
                label: t('descriptionMenu', { field: label(place) }),
                item: t('descriptionRemove', { n: place }),
                onRemove: () => {
                  setPending(false);
                  // After the menu has closed and given the focus back to a
                  // trigger that is gone with the set.
                  setTimeout(() => setFocusAfter({ count, testId: ADD_DESCRIPTION }));
                },
              }}
              data-testid={descriptionTestId(place)}
            />
          </div>
        ),
      ]}
      {!pending && addable && (
        <div className="af-add-description">
          <Button
            onClick={() => {
              if (behind) return;
              adding.current = null;
              setSetKey((key) => key + 1);
              setPending(true);
              setFocusAfter({ count, testId: firstField(place) });
            }}
            data-testid={ADD_DESCRIPTION}
          >
            {t('descriptionAdd')}
          </Button>
        </div>
      )}
    </div>
  );
}
