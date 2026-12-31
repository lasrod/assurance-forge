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
// Add a description.

import { appliedInPlace } from '../shared/applyTyped';
import { composing } from '../shared/composing';
import { useEffect, useLayoutEffect, useRef, useState, type FocusEvent, type KeyboardEvent } from 'react';
import type { EditLanguages, ElementDetails, LangText, NodeKind } from '../core/Core';
import { FieldAction, HelpTip } from '../design';
import { OPENS, textNamed } from './keptDraft';
import { TextInLanguages, typesOutside } from './LanguageFields';
import { languagesUnknown, primary } from '../languages/languages';
import { switched, useLanguageView } from '../languages/languageView';
import type { MessageKey } from '../i18n/messages';
import type { TextAnswer, TextOutcome } from './textDraft';
import { applyShortcut } from '../shell/shortcuts';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The edits of a node's further descriptions, each answering what the core
 * made of it. A description is named by its `key`, its SACM id as the
 * details give it, which names it wherever the edits made meanwhile have
 * moved it; `place` is the number its label shows, for what is said. An
 * add gives the key of the description it made to `made`. A set's key may
 * be the answer of the add that makes its description, null if that add
 * was refused: it is sent at once, among the edits a save waits for, and
 * made once the key is known; with none, its text is added instead, its
 * key given to `made`. A removal's key may be that answer too: with none,
 * and for a text emptied, nothing is made. `onMade` hears the revision an
 * applied text made, for its field (`TextProperty`).
 */
export interface FurtherDescriptionEdits {
  add: (id: string, about: NodeKind, text: string, language: string, place: number, made: (key: string) => void, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  set: (id: string, about: NodeKind, key: string | Promise<string | null>, place: number, text: string, language: string, made?: (key: string) => void, onMade?: (revision: number) => void) => Promise<TextOutcome>;
  remove: (id: string, about: NodeKind, key: string | Promise<string | null>, place: number) => Promise<TextOutcome>;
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

/** What the fields of a description there is have sent: the last text of each language with the revision it made, and what names the description once they leave it none. */
interface Touched {
  texts: Map<string, { text: string; made?: number; refused?: boolean }>;
  gone?: { key: Promise<string | null>; made?: number };
}

const EMPTY: LangText = { values: [], shown: null };

/** The key of a description still to be made, and what tells it, the first time only. */
function keyToTell(): { key: Promise<string | null>; tell: (key: string | null) => void } {
  let tell: (key: string | null) => void = () => {};
  const key = new Promise<string | null>((resolve) => (tell = resolve));
  return { key, tell };
}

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
  // an edit has moved into its place, and its edits name it.
  const keys = details.furtherDescriptionKeys ?? [];
  const keyOf = (at: number) => keys[at] ?? '';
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
  const newKey = `new${setKey}`;
  // The set shown now: an answer for a set gone is not this one's.
  const current = useRef(newKey);
  current.current = newKey;
  // The key of the description the set's add will make, null if refused:
  // another field of the set applied before it is answered writes that
  // description's language, not another description. `texts` are the
  // languages sent a text: with the last of them emptied it is gone.
  const adding = useRef<{ key: Promise<string | null>; texts: Set<string>; made?: number } | null>(null);
  // The key of the description the set's own add made, as the add answers.
  const [madeKey, setMadeKey] = useState<string | null>(null);
  // The description the set made and then emptied, and the revision that made
  // of it: held at it or later, an Undo brought it back, or it never went.
  const [emptied, setEmptied] = useState<{ key: string; made: number } | null>(null);
  // What the fields of a description there is have sent since it was drawn:
  // the last text of each language, and, once they leave it none, what names
  // the description from then on: nothing, so the next text makes another,
  // or the same again if that did not come to be (#1812).
  const touched = useRef(new Map<string, Touched>());
  // Each description a set's own add made here, by what names it, keyed as
  // the set was, so its fields stay with their focus and draft wherever it
  // moves after, and when another is added (#1769).
  const [adopted, setAdopted] = useState<ReadonlyMap<string, string>>(new Map());
  // The set becomes it once the details hold it, whatever else changed.
  const holding = madeKey ?? (emptied !== null && revision >= emptied.made ? emptied.key : null);
  const made = pending && holding !== null && keys.includes(holding) ? holding : null;
  const keptKey = (of: string) => (of === made ? newKey : adopted.get(of));
  useEffect(() => {
    if (made === null) return;
    setAdopted((before) => new Map(before).set(made, newKey));
    setPending(false);
    setMadeKey(null);
    setEmptied(null);
    adding.current = null;
  }, [made, newKey]);
  // Its add taken back before it was shown: the next text is an add again (#1812).
  const heldKeys = keys.join(' ');
  useEffect(() => {
    const by = adding.current;
    if (!pending || madeKey === null || by?.made === undefined || revision < by.made || heldKeys.split(' ').includes(madeKey)) return;
    adding.current = null;
    setMadeKey(null);
  }, [pending, madeKey, revision, heldKeys]);
  useLayoutEffect(() => {
    if (focusAfter === null || focusAfter.count !== count) return;
    // Not while the person types elsewhere by now (#1769).
    if (typesOutside(null)) {
      setFocusAfter(null);
      return;
    }
    const target = box.current?.querySelector<HTMLElement>(`[data-testid="${focusAfter.testId}"]`);
    if (target) {
      target.focus();
      setFocusAfter(null);
    }
  }, [focusAfter, count]);
  // The field in the language the switch is on (#1454); with no switch, the
  // one the interface's language is written in, where it is one of the two,
  // else the English one.
  const view = useLanguageView();
  const firstField = (place: number) => {
    const second = languages.second;
    const id = descriptionTestId(place);
    if (view) return switched(languages) && view.on === 'second' ? `${id}-second` : id;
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
              what={null}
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
    if (!empty(set)) return;
    setPending(false);
    // Applied with the focus kept, by Ctrl+S (#1958): it goes where Escape puts it.
    if (appliedInPlace(event.target)) setFocusAfter({ count, testId: ADD_DESCRIPTION });
  };
  const escape = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key !== 'Escape' || composing(event.nativeEvent) || !empty(event.currentTarget)) return;
    setPending(false);
    setFocusAfter({ count, testId: ADD_DESCRIPTION });
  };
  // The set goes, its add perhaps on its way: what that makes is removed as
  // soon as it is named, as the user took it away (#1769).
  const removeSet = () => {
    const sent = adding.current;
    adding.current = null;
    setPending(false);
    if (sent) void edits.remove(details.id, details.kind, sent.key, place);
    // After the menu has closed and given the focus back to a
    // trigger that is gone with the set.
    setTimeout(() => setFocusAfter({ count, testId: ADD_DESCRIPTION }));
  };
  // A language of what the set's add makes has no text by now: with the last
  // of its texts the description goes, and the next text typed makes another.
  // Known as it is sent, as that text can be typed before the answer (#1769).
  const without = (sent: { texts: Set<string> }, language: string) => {
    sent.texts.delete(language);
    if (sent.texts.size > 0 || adding.current !== sent) return;
    adding.current = null;
    setMadeKey(null);
  };
  /** With nothing made by the last command sent of the set, none is on its way: the next text is an add. */
  const leftBy = (sent: { key: Promise<string | null> }) => {
    const last = sent.key;
    void last.then((of) => {
      if (of === null && sent.key === last && adding.current === sent) adding.current = null;
    });
  };
  /** What the fields of the description at `at` have sent, unless it was emptied and what is drawn since holds it all the same: an Undo brought it back. */
  const touchedAt = (at: number): Touched => {
    const known = touched.current.get(keyOf(at));
    return !known || (known.gone?.made !== undefined && revision >= known.gone.made) ? { texts: new Map() } : known;
  };
  const setTo = (at: number, text: string, language: string, onMade?: (revision: number) => void) => {
    const named = keyOf(at);
    const sent = touchedAt(at);
    touched.current.set(named, sent);
    const { texts } = sent;
    const mine: { text: string; made?: number; refused?: boolean } = { text };
    texts.set(language, mine);
    const change = (key: string | Promise<string | null>, made?: (key: string) => void, heard?: (revision: number) => void) => {
      const answer = edits.set(details.id, details.kind, key, at + 2, text, language, made, (revision) => {
        mine.made = revision;
        heard?.(revision);
        onMade?.(revision);
      });
      const not = () => {
        if (mine.made !== undefined) return;
        mine.refused = true;
        if (texts.get(language) === mine) texts.delete(language);
      };
      void answer.then(not, not);
      return answer;
    };
    const others = [...texts].flatMap(([lang, each]) => (lang === language ? [] : [each]));
    const empties = text.trim() === '';
    if (sent.gone) {
      const before = sent.gone.key;
      const { key, tell } = keyToTell();
      // Emptied again, what took its place goes, unless its other language has a text.
      if (empties && others.some((each) => each.text.trim() !== '')) return change(before);
      sent.gone.key = key;
      if (!empties) void before.then((of) => of !== null && tell(of));
      const answer = empties ? change(before, undefined, () => tell(null)) : change(before, tell);
      const over = () => void before.then(tell);
      void answer.then(over, over);
      return answer;
    }
    const stands = new Map(further[at]!.values.map((each) => [each.lang || languages.english, each.text]));
    for (const [lang, each] of texts) if (each.made === undefined || each.made > revision) stands.set(lang, each.text);
    if (!empties || [...stands.values()].some((each) => each.trim() !== '')) return change(named);
    const { key, tell } = keyToTell();
    const gone: NonNullable<Touched['gone']> = { key };
    sent.gone = gone;
    const answer = change(named, undefined, (revision) => {
      // Its other language was not emptied after all: it is still there.
      if (others.some((each) => each.refused)) return;
      gone.made = revision;
      tell(null);
    });
    const not = () => {
      tell(named);
      if (gone.made === undefined && sent.gone === gone) sent.gone = undefined;
    };
    void answer.then(not, not);
    return answer;
  };
  const remove = async (index: number) => {
    if (behind) return;
    const outcome = await edits.remove(details.id, details.kind, touchedAt(index - 1).gone?.key ?? keyOf(index - 1), index + 1);
    if (outcome !== 'applied') return;
    // The next one now has its place; after the last, the add button.
    setFocusAfter({ count: count - 1, testId: index < count ? (view ? firstField(index + 1) : descriptionTestId(index + 1)) : ADD_DESCRIPTION });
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
          const own = keptKey(keyOf(at)) ?? `d ${keyOf(at)}`;
          return (
            // Keyed by what names it, one a set made keyed as the set.
            <div className="af-further-description" key={own}>
              <TextInLanguages
                label={label(index + 1)}
                texts={unshown(texts)}
                languages={languages}
                t={t}
                of={revision}
                what={textNamed('description', keyOf(at))}
                waiting={behind}
                onCommit={(text, language, onMade) => setTo(at, text, language, onMade)}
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
        pending && made === null && (
          <div className="af-further-description" key={newKey} onBlur={leave} onKeyDown={escape} data-testid="element-description-new">
            <TextInLanguages
              label={label(place)}
              texts={EMPTY}
              languages={languages}
              t={t}
              of={revision}
              what={textNamed('description', null)}
              waiting={behind}
              onCommit={(text, language, onMade) => {
                const sent = adding.current;
                const set = newKey;
                if (text.trim() === '') {
                  if (!sent) return Promise.resolve('unchanged');
                  without(sent, language);
                  const { key } = sent;
                  const went = adding.current === null;
                  // Not once another text has been sent of the set, or it is gone.
                  const left = (made: number) => void key.then((of) => of !== null && went && adding.current === null && current.current === set && setEmptied({ key: of, made }));
                  const cleared = edits.set(details.id, details.kind, key, place, '', language, undefined, (revision) => {
                    left(revision);
                    onMade?.(revision);
                  });
                  const not = (outcome?: TextOutcome) => void (outcome !== 'applied' && left(0));
                  void cleared.then(not, () => not());
                  return cleared;
                }
                setEmptied(null);
                // Not once the set has left what it makes, emptied: that goes.
                const madeBy = (by: typeof adding.current) => (key: string) => {
                  if (current.current === set && adding.current === by) setMadeKey(key);
                };
                // The first revision the set's texts made is the one its description came with.
                const heard = (by: NonNullable<typeof adding.current>) => (revision: number) => {
                  by.made ??= revision;
                  onMade?.(revision);
                };
                // The description the add makes, named by the key it answers
                // with: set there once it is made, sent now, so a save waits
                // for it.
                if (sent) {
                  const first = !sent.texts.has(language);
                  sent.texts.add(language);
                  // Its add refused, this makes the description instead: what
                  // is sent after it is of that one, whichever it is.
                  const before = sent.key;
                  const { key, tell } = keyToTell();
                  sent.key = key;
                  const change = edits.set(details.id, details.kind, before, place, text, language, (of) => {
                    tell(of);
                    madeBy(sent)(of);
                  }, heard(sent));
                  const over = (outcome?: TextAnswer) => {
                    void before.then(tell);
                    if (first && outcome !== 'applied' && outcome !== 'unchanged') without(sent, language);
                  };
                  void before.then((of) => of !== null && tell(of));
                  void change.then(over, () => over());
                  leftBy(sent);
                  return change;
                }
                const { key, tell } = keyToTell();
                const mine = { key, texts: new Set([language]) };
                adding.current = mine;
                const add = edits.add(details.id, details.kind, text, language, place, (of) => {
                  tell(of);
                  madeBy(mine)(of);
                }, heard(mine));
                // Refused, the set stays the user's, its add not on its way.
                void add.then(
                  () => tell(null),
                  () => tell(null),
                );
                leftBy(mine);
                return add;
              }}
              hint={hint}
              help={count === 0 ? help : undefined}
              multiline
              // As a description's, so the set is the same fields once added;
              // here it takes the set away, and what its add makes.
              removeMenu={{
                label: t('descriptionMenu', { field: label(place) }),
                item: t('descriptionRemove', { n: place }),
                onRemove: removeSet,
              }}
              data-testid={descriptionTestId(place)}
            />
          </div>
        ),
      ]}
      {!pending && addable && (
        // DATUM's text action at the end of a list of groups of fields (lasrod/datum-ui#288).
        <FieldAction
          className="af-add-description"
          onClick={() => {
            if (behind) return;
            adding.current = null;
            setMadeKey(null);
            setEmptied(null);
            setSetKey((key) => key + 1);
            setPending(true);
            setFocusAfter({ count, testId: firstField(place) });
          }}
          {...{ [OPENS]: textNamed('description', null) ?? undefined }}
          data-testid={ADD_DESCRIPTION}
        >
          {t('descriptionAdd')}
        </FieldAction>
      )}
    </div>
  );
}
