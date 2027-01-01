// @vitest-environment happy-dom
//
// Further descriptions against a small core that holds them (#1812): each
// command is made, answered and drawn in turn, so that what the case ends
// with is seen, and not only what was sent. The commands are as
// `furtherDescription` of useTextCommands.ts sends them.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { EditLanguages, ElementDetails } from '../core/Core';
import { translate } from '../i18n/messages';
import { FurtherDescriptions, type FurtherDescriptionEdits } from './FurtherDescriptions';
import { fileShown } from './keptDraft';
import type { TextOutcome } from './textDraft';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const LANGUAGES: EditLanguages = { interface: 'en', english: 'en', second: 'ja', others: [] };

/** A description the core holds: what names it, and its text by language. */
interface Held {
  key: string;
  texts: Record<string, string>;
}

let host: HTMLElement;
let root: Root;
let held: Held[];
let past: Held[][];
let revision: number;
/** The commands sent and not yet made, and the answers of those made and not yet given. */
let commands: (() => Promise<void>)[];
let answers: (() => void)[];
let refuses: boolean;

type Made = (revision: number) => void;

/** What a command makes of the case: the descriptions after it, null for no change, or a refusal. */
function send(change: () => Promise<Held[] | null | 'refused'>, onMade?: Made): Promise<TextOutcome> {
  return new Promise((resolve) =>
    commands.push(async () => {
      const made = refuses ? 'refused' : await change();
      refuses = false;
      const refused = made === 'refused';
      const next = made === 'refused' ? null : made;
      if (next !== null) {
        past.push(held);
        held = next;
        revision += 1;
        onMade?.(revision);
      }
      answers.push(() => resolve(refused ? 'refused' : next === null ? 'unchanged' : 'applied'));
    }),
  );
}
const edits: FurtherDescriptionEdits = {
  set: (_id, _about, key, _place, text, language, onMade) =>
    send(async () => {
      if (!held.some((each) => each.key === key)) return 'refused';
      if ((held.find((each) => each.key === key)?.texts[language] ?? '') === text) return null;
      return held
        .map((each) => {
          if (each.key !== key) return each;
          const texts = Object.fromEntries(Object.entries({ ...each.texts, [language]: text }).filter(([, now]) => now !== ''));
          return { key, texts };
        })
        .filter((each) => Object.keys(each.texts).length > 0);
    }, onMade),
  remove: (_id, _about, key) =>
    send(async () => (held.some((each) => each.key === key) ? held.filter((each) => each.key !== key) : 'refused')),
};

/** Makes the next command. */
const make = () => act(async () => commands.shift()!());
/** Gives the answer of the first command made and not answered. */
const answer = () => act(async () => answers.shift()!());
/** Shows the case as it is now. */
const draw = () =>
  act(async () =>
    root.render(
      <FurtherDescriptions
        details={
          {
            id: 'G1',
            kind: 'goal',
            statementTexts: { values: [{ lang: 'en', text: 'Safe.' }], shown: 0 },
            furtherDescriptions: held.map((each) => ({ values: Object.entries(each.texts).map(([lang, text]) => ({ lang, text })), shown: null })),
            furtherDescriptionKeys: held.map((each) => each.key),
            descriptionsRefusal: null,
          } as unknown as ElementDetails
        }
        revision={revision}
        languages={LANGUAGES}
        t={(key, values) => translate('en', key, values)}
        behind={false}
        edits={edits}
      />,
    ),
  );
/** Every command made, answered and drawn, one after another. */
const settle = async () => {
  while (commands.length + answers.length > 0) {
    if (answers.length === 0) await make();
    await answer();
    await draw();
  }
};
/** Undo, made and drawn before anything else is answered. */
const undo = async () => {
  held = past.pop()!;
  revision += 1;
  await draw();
};

const testid = (id: string) => host.querySelector<HTMLElement>(`[data-testid="${id}"]`);
const field = (id: string) => testid(id) as HTMLTextAreaElement;
const type = (at: HTMLTextAreaElement, text: string) =>
  act(async () => {
    at.focus();
    Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype, 'value')?.set?.call(at, text);
    at.dispatchEvent(new Event('input', { bubbles: true }));
  });
const key = (at: HTMLElement, name: string) => act(async () => void at.dispatchEvent(new KeyboardEvent('keydown', { key: name, ctrlKey: name === 'Enter', bubbles: true, cancelable: true })));
/** Types `text` and applies it, the focus staying in the field. */
const apply = async (at: HTMLTextAreaElement, text: string) => {
  await type(at, text);
  await key(at, 'Enter');
};
const texts = () => held.map((each) => each.texts);

beforeEach(async () => {
  fileShown();
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
  held = [];
  past = [];
  revision = 1;
  commands = [];
  answers = [];
  refuses = false;
  await draw();
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a text undone before its answer is given (#1812)', () => {
  beforeEach(async () => {
    held = [{ key: 'D2', texts: { en: 'Old' } }];
    await draw();
  });

  it('does not come back on Escape', async () => {
    const at = field('element-description-2');
    await apply(at, 'New');
    await make();
    await undo();
    await answer();
    await type(at, 'Newer');
    await key(at, 'Escape');
    expect(at.value).toBe('Old');
  });

  for (const answered of [true, false]) {
    it(`typed again ${answered ? 'after' : 'before'} the answer, is sent`, async () => {
      const at = field('element-description-2');
      await apply(at, 'New');
      await make();
      await undo();
      if (answered) await answer();
      await apply(at, 'New');
      await settle();
      expect(texts()).toEqual([{ en: 'New' }]);
      expect(at.value).toBe('New');
    });
  }
});

describe('a description there is, emptied and typed in again before it is drawn so (#1812)', () => {
  const show = async (texts: Record<string, string>) => {
    held = [{ key: 'D2', texts }];
    await draw();
    return field('element-description-2');
  };

  it('is gone, and what is typed after it is refused: nothing makes another (#2017)', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await settle();
    expect(held).toEqual([]);
  });

  it('with a text in the other language, is the same one', async () => {
    const at = await show({ en: 'Old', ja: '古い' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await settle();
    expect(held).toEqual([{ key: 'D2', texts: { en: 'Replacement', ja: '古い' } }]);
  });

  it('its emptying refused, is the same one', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await apply(at, 'Replacement');
    refuses = true;
    await settle();
    expect(held).toEqual([{ key: 'D2', texts: { en: 'Replacement' } }]);
  });

  it('its emptying undone, is the same one', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await make();
    await undo();
    await answer();
    await apply(at, 'Replacement');
    await settle();
    expect(held).toEqual([{ key: 'D2', texts: { en: 'Replacement' } }]);
  });

  it('with one of its languages not emptied after all, is the same one', async () => {
    const at = await show({ en: 'Old', ja: '古い' });
    const second = field('element-description-2-second');
    await apply(at, '');
    await apply(second, '');
    await apply(second, '新しい');
    refuses = true;
    await settle();
    expect(held).toEqual([{ key: 'D2', texts: { en: 'Old', ja: '新しい' } }]);
  });
});
