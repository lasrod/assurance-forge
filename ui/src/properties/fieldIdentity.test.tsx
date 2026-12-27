// @vitest-environment happy-dom
//
// Which text of the case a field is of (`textNamed`, S11): a text not
// applied is kept for that one. Every field of each panel is typed in and
// refused, in both languages and with the parts of the case in another
// order; the command it sends says what it writes. Two that write different
// things are never the same text, and one is the same wherever it is drawn.

import { act, type ComponentProps, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { describe, expect, it } from 'vitest';
import type { Glossary } from '../core/Core';
import { translate, type MessageKey } from '../i18n/messages';
import { LanguageViewContext, type LanguageView } from '../languages/languageView';
import { GlossaryPanel, type GlossaryActions } from '../panels/GlossaryPanel';
import { PatternProperties } from '../patterns/PatternProperties';
import { ElementProperties, type Details } from './ElementProperties';
import { fileShown, keyOf, textNamed, unappliedTexts } from './keptDraft';
import { PackageProperties } from './PackageProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const languages = { interface: 'en', english: 'en', second: 'ja', others: [] };
const none = { values: [], shown: null };
const nothing = () => {};

/** What the fields sent: what each writes, without its text. */
let sent: string[];
const refuse = async (...what: unknown[]) => {
  sent.push(JSON.stringify(what));
  return 'refused' as const;
};
const answered = async (...what: unknown[]) => ({ outcome: await refuse(...what), code: null, publish: null });

const artifact = (id: string) => ({
  artifact: id, name: null, nameLanguage: null, version: '1', date: null, owner: null, status: null,
  covers: ['unit', 'rig'].map((key) => ({ input: key, key, name: key, nameLanguage: 'en', version: '1' })),
});
/** `turned`: each list of parts in the other order. */
const order = <T,>(turned: boolean, ...parts: T[]) => (turned ? parts.reverse() : parts);

/** Element Properties of a node, with its evidence where it is given any. */
function Element({ id, view, turned, evidence, make }: { id: string; view: LanguageView; turned: boolean; evidence?: { resources: string[]; artifacts: string[]; revision?: number }; make?: (...args: never[]) => Promise<unknown> }) {
  const row = evidence && {
    id, identifier: id, hrefs: [],
    cites: [...evidence.resources.map((each) => ({ id: each, class: 'Resource', name: null, nameLanguage: null })), ...evidence.artifacts.map((each) => ({ id: each, class: 'Artifact', name: null, nameLanguage: null }))],
    locations: [],
    artifacts: evidence.artifacts.map(artifact),
  };
  const details = {
    type: 'element', revision: 1,
    element: {
      id, kind: evidence ? 'solution' : 'goal', reference: null, identifier: id, name: null, nameLanguage: null,
      statementTexts: { values: [{ lang: 'en', text: 'Safe.' }], shown: 0 },
      furtherDescriptions: [none, none], furtherDescriptionKeys: order(turned, 'D1', 'D2'), descriptionsRefusal: null,
      participantRefusal: null, participantTexts: none,
      evidence: [], publicIn: [], confidenceFor: [], termContexts: [], sources: [], codes: [],
    },
  } as unknown as Details;
  const props = {
    details, selected: id, t, language: 'en', languages, languageView: view,
    onText: (of: string, field: string, _text: string, _about: unknown, _onMade: unknown, language: string) => refuse('text', of, field, field === 'identifier' ? '' : language),
    furtherDescriptions: {
      add: (of: string, _about: unknown, _text: string, language: string) => refuse('description', of, 'new', language),
      set: (of: string, _about: unknown, key: string, _place: number, _text: string, language: string) => refuse('description', of, key, language),
      remove: refuse,
    },
    terms: { terms: null }, guidelines: { findings: [], candidates: [], proposals: [], passes: [], requests: [] },
    evidence: {
      row: row ?? null, rows: row ? [row] : [], revision: evidence?.revision ?? null, opener: { open: nothing, link: () => ({ onClick: nothing, opensLabel: '' }) },
      onLocation: make ?? ((of: string, resource: string | null, _text: string, _shared: unknown, language: string) => refuse('location', of, resource, language)),
      onArtifact: make ?? ((of: string, each: string | null, field: string, _text: string, _shared: unknown, language: string) => refuse('artifact', of, each, field, field === 'name' ? language : '')),
      onCovers: (of: string, each: string, key: string) => answered('covers', of, each, key),
      onStopCiting: answered,
    },
    marks: {}, onUndo: nothing, onOpenAway: nothing, onOpenModule: nothing,
  };
  return <ElementProperties {...(props as unknown as ComponentProps<typeof ElementProperties>)} />;
}

const term = (id: string) => ({ id, kind: 'term', value: id, name: null, nameLanguage: null, definitionTexts: none, source: null, categories: [], uses: 0 });
const glossary = { revision: 1, packages: [{ id: 'terms', name: null, nameLanguage: null, addable: true, terms: ['T1', 'T2'].map(term), categories: [{ id: 'C1', name: null, nameLanguage: null }] }] } as unknown as Glossary;
const glossaryActions = {
  setTermText: (id: string, field: string, _text: string, language: string) => refuse('term', id, field, field === 'text' || field === 'source' ? '' : language),
  setCategoryName: (id: string, _text: string, language: string) => refuse('category', id, language),
  setGlossaryName: (pkg: { id: string }, _text: string, language: string) => refuse('glossary', pkg.id, language),
  uses: async () => null,
} as unknown as GlossaryActions;

type Drawn = { view: LanguageView; turned: boolean };
/** Each panel with fields, and how many different texts its fields write, in both languages. */
const PANELS: [string, number, (drawn: Drawn) => ReactNode][] = [
  // ID; name, statement, participant, two descriptions and a new one in two languages.
  ['a node', 13, (drawn) => <Element id="G1" {...drawn} />],
  ['another node', 13, (drawn) => <Element id="G2" {...drawn} />],
  // Named as the pattern's own fields might be.
  ['a node with the id pattern', 13, (drawn) => <Element id="pattern" {...drawn} />],
  // The node's, and: two locations and two artifacts' names in two languages, four more of each artifact and two versions covered.
  ['a Solution', 13 + 4 + 4 + 8 + 4, (drawn) => <Element id="Sn1" {...drawn} evidence={{ resources: order(drawn.turned, 'R1', 'R2'), artifacts: order(drawn.turned, 'A1', 'A2') }} />],
  // What it cites is still to be made: a location and an artifact's name in two languages, and the artifact's four more.
  ['a Solution citing nothing', 13 + 2 + 2 + 4, (drawn) => <Element id="Sn2" {...drawn} evidence={{ resources: [], artifacts: [] }} />],
  ['a term', 6, ({ view }) => <Terms view={view} at="T1" />],
  ['another term', 6, ({ view }) => <Terms view={view} at="T2" />],
  ['a category', 2, ({ view }) => <Terms view={view} at="C1" />],
  ['a glossary', 2, ({ view }) => <Terms view={view} at="terms" />],
  ['a module', 2, ({ view }) => (
    <LanguageViewContext.Provider value={view}>
      <PackageProperties shown={{ package: { id: 'M1', name: 'M1', kind: 'ArgumentPackage', description: none }, revision: 1, readOnly: false, onDescription: (_text: string, language: string) => refuse('package', 'M1', language), onRename: null } as unknown as ComponentProps<typeof PackageProperties>['shown']} languages={languages} t={t} />
    </LanguageViewContext.Provider>
  )],
  // An identifier and a version; a name and eleven texts, and two parameters' definitions, in two languages.
  ['a pattern', 2 + 2 * (1 + 11 + 2), ({ view, turned }) => (
    <PatternProperties
      pattern={{ name: null, nameLanguage: null, identifier: null, version: null, topicTexts: [], parameters: order(turned, 'P1', 'P2').map((id) => ({ token: `{${id}}`, term: id, definition: null, definitionTexts: none, nodes: ['G1'], refusal: null })) } as unknown as ComponentProps<typeof PatternProperties>['pattern']}
      revision={1} t={t} languages={languages} languageView={view} holds="1"
      onText={(topic, _text, language) => refuse('pattern', topic, topic === 'identifier' || topic === 'version' ? '' : language)}
      parameters={{ declare: async () => ({ element: null }), define: (of, _text, language) => refuse('parameter', of, language), remove: async () => ({ outcome: 'refused' }), nodes: (ids) => ids.join() }}
    />
  )],
];
function Terms({ view, at }: { view: LanguageView; at: string }) {
  return <GlossaryPanel glossary={glossary} t={t} selected={at} onSelect={nothing} actions={glossaryActions} onAddTerm={nothing} onAddGlossary={nothing} languages={languages} languageView={view} />;
}

/** Types in each field drawn, has it refused, and answers what each wrote with the text it is of. */
async function typedIn(panel: (drawn: Drawn) => ReactNode, on: LanguageView['on'], turned: boolean): Promise<[string, string][]> {
  fileShown();
  const host = document.body.appendChild(document.createElement('div'));
  const root = createRoot(host);
  const view = { on, choose: nothing, replacing: null, replace: nothing } as unknown as LanguageView;
  await act(async () => root.render(panel({ view, turned })));
  await act(async () => host.querySelector<HTMLElement>('[data-testid="element-description-add"]')?.click());
  const pairs: [string, string][] = [];
  for (const field of host.querySelectorAll<HTMLInputElement | HTMLTextAreaElement>('.af-text-property :is(input, textarea)')) {
    sent = [];
    await act(async () => {
      Object.getOwnPropertyDescriptor(field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype, 'value')!.set!.call(field, 'Typed');
      field.dispatchEvent(new Event('input', { bubbles: true }));
    });
    await act(async () => void field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', ctrlKey: true, bubbles: true })));
    expect(sent, field.dataset.testid).toHaveLength(1);
    const place = unappliedTexts().find((each) => each.field === field)?.place;
    expect(place, field.dataset.testid).toBeTruthy();
    pairs.push([sent[0], keyOf(place!)]);
  }
  await act(async () => root.unmount());
  host.remove();
  return pairs;
}

describe('which text of the case a field is of (S11)', () => {
  it('is one for each thing written, and the same wherever it is drawn', async () => {
    const texts = new Map<string, string>();
    for (const [name, count, panel] of PANELS) {
      const here = new Set<string>();
      for (const on of ['english', 'second'] as const) {
        for (const turned of [false, true]) {
          for (const [written, text] of await typedIn(panel, on, turned)) {
            here.add(written);
            expect(texts.get(written) ?? text, `${name}: ${written}`).toBe(text);
            texts.set(written, text);
          }
        }
      }
      expect(here.size, `${name}: ${[...here].join(' ')}`).toBe(count);
    }
    expect(new Set(texts.values()).size).toBe(texts.size);
    // Every panel, four times: slow on a busy machine.
  }, 30_000);

  it('is not an artifact’s cited after a text for a new one was not applied', async () => {
    fileShown();
    const host = document.body.appendChild(document.createElement('div'));
    const root = createRoot(host);
    const view = { on: 'english', choose: nothing, replacing: null, replace: nothing } as unknown as LanguageView;
    const draw = (evidence: { resources: string[]; artifacts: string[] }) => act(async () => root.render(<Element id="Sn2" view={view} turned={false} evidence={evidence} />));
    const field = (id: string) => host.querySelector<HTMLInputElement>(`[data-testid="${id}"]`)!;
    await draw({ resources: [], artifacts: [] });
    for (const id of ['element-location', 'element-version']) {
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field(id), 'Kept');
        field(id).dispatchEvent(new Event('input', { bubbles: true }));
      });
      await act(async () => void field(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
      expect(field(id).value).toBe('Kept');
    }
    await draw({ resources: ['R1'], artifacts: ['A1'] });
    expect([field('element-location').value, field('element-version').value]).toEqual(['', '1']);
    expect(unappliedTexts()).toHaveLength(2);
    await draw({ resources: [], artifacts: [] });
    expect([field('element-location').value, field('element-version').value]).toEqual(['Kept', 'Kept']);
    await act(async () => root.unmount());
    host.remove();
  });

  it.each([
    ['another field', 'element-artifact-name', 'element-version', 'element-owner'],
    ['the same field', 'element-location', 'element-location', 'element-date'],
  ])('is what the first of two texts makes where the second, in %s, fails: the fields stay', async (_where, first, second, typing) => {
    fileShown();
    const host = document.body.appendChild(document.createElement('div'));
    const root = createRoot(host);
    const view = { on: 'english', choose: nothing, replacing: null, replace: nothing } as unknown as LanguageView;
    const answers: ((outcome: 'applied' | 'refused') => void)[] = [];
    const later = (...args: unknown[]) =>
      new Promise<'applied' | 'refused'>((resolve) =>
        answers.push((outcome) => {
          if (outcome === 'applied') (args.at(-1) as (revision: number, created: string[]) => void)(2, ['R1', 'A1']);
          resolve(outcome);
        }),
      );
    const draw = (evidence: { resources: string[]; artifacts: string[] }) => act(async () => root.render(<Element id="Sn2" view={view} turned={false} evidence={evidence} make={later} />));
    const field = (id: string) => host.querySelector<HTMLInputElement>(`[data-testid="${id}"]`)!;
    const type = (id: string, text: string) =>
      act(async () => {
        field(id).focus();
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field(id), text);
        field(id).dispatchEvent(new Event('input', { bubbles: true }));
      });
    const enter = (id: string) => act(async () => void field(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
    await draw({ resources: [], artifacts: [] });
    await type(first, 'First');
    await enter(first);
    await type(second, 'Second');
    await enter(second);
    await type(typing, 'O');
    const [typed, kept] = [field(typing), field(second)];
    const made = first === 'element-location' ? { resources: ['R1'], artifacts: [] } : { resources: [], artifacts: ['A1'] };
    await act(async () => answers[0]('applied'));
    await act(async () => answers[1]('refused'));
    await draw(made);
    expect(field(typing)).toBe(typed);
    expect(document.activeElement).toBe(typed);
    expect(typed.value).toBe('O');
    expect(field(second)).toBe(kept);
    expect(kept.value).toBe('Second');
    expect(kept.getAttribute('aria-invalid')).toBe('true');
    await act(async () => root.unmount());
    host.remove();
  });

  // The refusal of the second text, the answer of the first and the evidence read come in any order.
  it.each(
    (['element-version', 'element-location'] as const).flatMap((id) => ['refused, then read', 'read, then refused', 'read before the first is answered'].map((order) => [id, order] as const)),
  )('of %s is not that of what is cited later, where what the first made was undone before it was read: %s', async (id, order) => {
    fileShown();
    const host = document.body.appendChild(document.createElement('div'));
    const root = createRoot(host);
    const view = { on: 'english', choose: nothing, replacing: null, replace: nothing } as unknown as LanguageView;
    const sends: { made: (revision: number, created: string[]) => void; answer: (outcome: 'applied' | 'refused') => void }[] = [];
    const later = (...args: unknown[]) => new Promise<'applied' | 'refused'>((answer) => sends.push({ made: args.at(-1) as (revision: number, created: string[]) => void, answer }));
    const draw = (revision: number, resources: string[] = [], artifacts: string[] = []) => act(async () => root.render(<Element id="Sn2" view={view} turned={false} evidence={{ resources, artifacts, revision }} make={later} />));
    const field = () => host.querySelector<HTMLInputElement>(`[data-testid="${id}"]`)!;
    const send = async (text: string) => {
      await act(async () => {
        field().focus();
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field(), text);
        field().dispatchEvent(new Event('input', { bubbles: true }));
      });
      await act(async () => void field().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
    };
    const first = () => act(async () => sends[0].answer('applied'));
    const refuse = () => act(async () => sends[1].answer('refused'));
    await draw(1);
    await send('First');
    sends[0].made(2, ['R0', 'A0']);
    if (order !== 'read before the first is answered') await first();
    // Undone at 3, before the evidence of 2 was read.
    await send('Kept');
    expect(sends).toHaveLength(2);
    if (order === 'refused, then read') await refuse();
    await draw(3);
    if (order === 'read before the first is answered') await first();
    if (order !== 'refused, then read') await refuse();
    expect([field().value, field().getAttribute('aria-invalid')]).toEqual(['Kept', 'true']);
    await draw(4, ['R1'], ['A1']);
    expect([field().value, field().getAttribute('aria-invalid')]).toEqual([id === 'element-version' ? '1' : '', null]);
    await act(async () => root.unmount());
    host.remove();
  });

  it('is that of what a later text makes, sent before what the first made was read as undone: the field stays', async () => {
    fileShown();
    const host = document.body.appendChild(document.createElement('div'));
    const root = createRoot(host);
    const view = { on: 'english', choose: nothing, replacing: null, replace: nothing } as unknown as LanguageView;
    const sends: { made: (revision: number, created: string[]) => void; answer: (outcome: 'applied') => void }[] = [];
    const later = (...args: unknown[]) => new Promise<'applied'>((answer) => sends.push({ made: args.at(-1) as (revision: number, created: string[]) => void, answer }));
    const draw = (revision: number, artifacts: string[] = []) => act(async () => root.render(<Element id="Sn2" view={view} turned={false} evidence={{ resources: [], artifacts, revision }} make={later} />));
    const field = (id: string) => host.querySelector<HTMLInputElement>(`[data-testid="${id}"]`)!;
    await draw(1);
    for (const [at, id] of ['element-artifact-name', 'element-version'].entries()) {
      await act(async () => {
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!.call(field(id), 'Text');
        field(id).dispatchEvent(new Event('input', { bubbles: true }));
      });
      await act(async () => void field(id).dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })));
      if (at === 0) {
        sends[0].made(2, ['R0', 'A0']);
        await act(async () => sends[0].answer('applied'));
      }
    }
    await draw(3);
    const owner = field('element-owner');
    sends[1].made(4, ['A2']);
    await act(async () => sends[1].answer('applied'));
    await draw(4, ['A2']);
    expect(field('element-owner')).toBe(owner);
    await act(async () => root.unmount());
    host.remove();
  });

  it('is not known where a part has no id', () => {
    expect(textNamed('description', '')).toBeNull();
    expect(textNamed('description', null)).not.toBeNull();
    expect(textNamed('description', null)).not.toBe(textNamed('description', 'null'));
  });
});
