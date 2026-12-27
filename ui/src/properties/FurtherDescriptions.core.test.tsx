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
let named: number;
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
const add = (text: string, language: string, made?: (key: string) => void) => {
  const key = `D${(named += 1)}`;
  made?.(key);
  return [...held, { key, texts: { [language]: text } }];
};
const edits: FurtherDescriptionEdits = {
  add: (_id, _about, text, language, _place, made, onMade) => send(async () => add(text, language, made), onMade),
  set: (_id, _about, of, _place, text, language, made, onMade) =>
    send(async () => {
      const key = await of;
      if (key === null) return text.trim() === '' ? null : add(text, language, made);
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
  remove: (_id, _about, of) =>
    send(async () => {
      const key = await of;
      if (key === null) return null;
      return held.some((each) => each.key === key) ? held.filter((each) => each.key !== key) : 'refused';
    }),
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
const press = (at: HTMLElement) => act(async () => at.click());
const removeFirst = async () => {
  await press(host.querySelector<HTMLElement>('.datum-field-label-action')!);
  await press(document.querySelector<HTMLElement>('[role="menuitem"]')!);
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
  named = 1;
  commands = [];
  answers = [];
  refuses = false;
  await draw();
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe('a new description, with everything done in it before the first answer (#1812)', () => {
  const adding = async () => {
    await press(testid('element-description-add')!);
    return field('element-description-2');
  };

  it('holds both its languages', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await apply(field('element-description-2-second'), '範囲');
    await settle();
    expect(texts()).toEqual([{ en: 'Scope', ja: '範囲' }]);
    expect(testid('element-description-new')).toBeNull();
  });

  it('typed in again, is one with the last text, its field kept', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await apply(set, 'Scope of use');
    await settle();
    expect(texts()).toEqual([{ en: 'Scope of use' }]);
    expect(field('element-description-2')).toBe(set);
    expect(set.value).toBe('Scope of use');
  });

  it('emptied, is not there; typed in again, is one new', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await apply(set, '');
    await settle();
    expect(texts()).toEqual([]);
    await apply(set, 'Another');
    await settle();
    expect(texts()).toEqual([{ en: 'Another' }]);
  });

  it('emptied and typed in again at once, is one, the last', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await apply(set, '');
    await apply(set, 'Another');
    await settle();
    expect(texts()).toEqual([{ en: 'Another' }]);
  });

  it('removed, is not there', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await removeFirst();
    await settle();
    expect(texts()).toEqual([]);
    expect(testid('element-description-new')).toBeNull();
  });

  it('refused, is made by the text sent after it', async () => {
    const set = await adding();
    await apply(set, 'Scope');
    await apply(set, 'Scope of use');
    refuses = true;
    await settle();
    expect(texts()).toEqual([{ en: 'Scope of use' }]);
  });
});

describe('a text undone before its answer is given (#1812)', () => {
  beforeEach(async () => {
    held = [{ key: 'D2', texts: { en: 'Old' } }];
    named = 2;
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

  it('typed again in a new description, whose add is undone, is sent', async () => {
    await press(testid('element-description-add')!);
    await apply(field('element-description-3'), 'Second');
    await make();
    await undo();
    await answer();
    await type(field('element-description-3'), 'Second');
    await key(field('element-description-3'), 'Enter');
    await settle();
    expect(texts()).toEqual([{ en: 'Old' }, { en: 'Second' }]);
  });

  for (const how of ['undone', 'refused'] as const) {
    it(`emptied in a new description, and the emptying ${how}, is that description again, in its field`, async () => {
      await press(testid('element-description-add')!);
      const at = field('element-description-3');
      await apply(at, 'Second');
      await make();
      await answer();
      await apply(at, '');
      if (how === 'refused') refuses = true;
      await make();
      if (how === 'undone') await undo();
      await answer();
      await draw();
      expect(testid('element-description-new')).toBeNull();
      expect(field('element-description-3')).toBe(at);
      expect(document.activeElement).toBe(at);
      if (how === 'undone') expect(at.value).toBe('Second');
      await apply(at, 'Third');
      await settle();
      expect(texts()).toEqual([{ en: 'Old' }, { en: 'Third' }]);
    });
  }

  it('in a new description, whose add is undone, is an add again', async () => {
    await press(testid('element-description-add')!);
    const at = field('element-description-3');
    await apply(at, 'Second');
    await make();
    await undo();
    await answer();
    await apply(field('element-description-3'), 'Second again');
    await settle();
    expect(texts()).toEqual([{ en: 'Old' }, { en: 'Second again' }]);
  });
});

describe('a description there is, emptied and typed in again before it is drawn so (#1812)', () => {
  const show = async (texts: Record<string, string>) => {
    held = [{ key: 'D2', texts }];
    named = 2;
    await draw();
    return field('element-description-2');
  };

  it('is one with the last text', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await settle();
    expect(texts()).toEqual([{ en: 'Replacement' }]);
  });

  it('typed in twice, is one with the last', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await apply(at, 'Another');
    await settle();
    expect(texts()).toEqual([{ en: 'Another' }]);
  });

  it('with a text in the other language, is the same one', async () => {
    const at = await show({ en: 'Old', ja: '古い' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await settle();
    expect(held).toEqual([{ key: 'D2', texts: { en: 'Replacement', ja: '古い' } }]);
  });

  it('both its languages emptied, is one new', async () => {
    const at = await show({ en: 'Old', ja: '古い' });
    await apply(at, '');
    await apply(field('element-description-2-second'), '');
    await apply(at, 'Replacement');
    await settle();
    expect(texts()).toEqual([{ en: 'Replacement' }]);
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

  it('emptied and typed in twice, is one with the last text', async () => {
    const at = await show({ en: 'Old' });
    for (const text of ['', 'First', '', 'Last']) await apply(at, text);
    await settle();
    expect(texts()).toEqual([{ en: 'Last' }]);
  });

  it('removed after it, is not there', async () => {
    const at = await show({ en: 'Old' });
    await apply(at, '');
    await apply(at, 'Replacement');
    await removeFirst();
    await settle();
    expect(texts()).toEqual([]);
  });
});

it('a description emptied and brought back does not take the place of one added after it (#1812)', async () => {
  await press(testid('element-description-add')!);
  const at = field('element-description-2');
  await apply(at, 'Scope');
  await make();
  await answer();
  await apply(at, '');
  await make();
  await answer();
  await draw();
  await act(async () => at.blur());
  expect(testid('element-description-new')).toBeNull();
  await undo();
  expect(texts()).toEqual([{ en: 'Scope' }]);
  await press(testid('element-description-add')!);
  expect(testid('element-description-new')).not.toBeNull();
  expect(field('element-description-3').value).toBe('');
});
