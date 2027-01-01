import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { AwayChoice, AwayChoices } from '../core/Core';
import { ALL_MODULES, awayRefusals, awayNameCell, awayStatementCell, awayCountText, awayModuleName, awayFilter, awayFirstModule, awayJoin, awayModuleOptions, awayModuleRows, awayModules, awayNothingToAdd, interfaceHint } from './AwayDialog';
import { awayItems } from '../diagram/addMenu';
import { translate } from '../i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const choice = (kind: AwayChoice['kind'], refusal: string | null, contextRefusal: string | null): AwayChoice => ({ kind, refusal, contextRefusal, described: [] });

const choices: AwayChoices = {
  revision: 3,
  kinds: [choice('goal', null, null), choice('assumption', null, null), choice('justification', 'AF-EDIT-064', 'AF-EDIT-064')],
  modules: [
    {
      id: 'b',
      identifier: 'Braking',
      elements: [
        { id: 'bg', kind: 'goal', identifier: 'BG1', name: 'BrakingSafe', statement: 'Braking is safe', nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null },
        { id: 'ba', kind: 'assumption', identifier: 'BA1', name: null, statement: null, nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null },
        { id: 'bg2', kind: 'goal', identifier: 'BG2', name: 'EmergencyStop', statement: 'Emergency braking stops the vehicle', nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null },
      ],
      interface: false,
      referenceRefusal: null,
      referenceContextRefusal: null,
      holdsModules: false,
      file: null,
    },
    { id: 'c', identifier: 'Steering', elements: [{ id: 'cg', kind: 'goal', identifier: 'CG1', name: null, statement: 'The watchdog stops a runaway', nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null }], interface: false, referenceRefusal: null, referenceContextRefusal: null, holdsModules: false, file: null },
  ],
  reference: { refusal: null, contextRefusal: null },
};

const ids = (rows: readonly { element: { identifier: string } }[]) => rows.map((row) => row.element.identifier);

describe('an away element’s menu items (W60)', () => {
  it('lists the kinds that can be added, joined as their kind or as context, and leaves out the others', () => {
    expect(awayItems(choices.kinds, en).map((item) => item.label)).toEqual(['Add Away Goal…', 'Add Away Assumption…']);
    expect(awayItems([choice('goal', 'AF-EDIT-012', null)], en).map((item) => item.kind)).toEqual(['goal']);
    expect(awayItems([choice('goal', 'AF-EDIT-012', 'AF-EDIT-012')], en)).toEqual([]);
    expect(awayItems(choices.kinds, ja).map((item) => item.label)).toEqual(['外部ゴールを追加…', '外部仮定を追加…']);
  });

  it('names an away solution and an away context (W66) in both languages', () => {
    const kinds = [choice('solution', null, null), choice('context', null, null)];
    expect(awayItems(kinds, en).map((item) => item.label)).toEqual(['Add Away Solution…', 'Add Away Context…']);
    expect(awayItems(kinds, ja).map((item) => item.label)).toEqual(['外部ソリューションを追加…', '外部コンテキストを追加…']);
  });
});

describe('a module with an interface (MX6, MX16)', () => {
  // The core lists of it only what its interface publishes; the dialog says so.
  const published: AwayChoices = { ...choices, modules: choices.modules.map((module) => (module.id === 'c' ? { ...module, elements: [], interface: true } : module)) };

  it('says, of it shown or of every module, that only what it publishes is listed, and nothing of a module without', () => {
    const modules = awayModules(published, 'goal');
    expect(interfaceHint(modules, 'c', en)).toBe(en('awayPublished'));
    expect(interfaceHint(modules, ALL_MODULES, en)).toBe(en('awayPublishedAll'));
    expect(interfaceHint(modules, 'b', en)).toBeNull();
    expect(interfaceHint(awayModules(choices, 'goal'), ALL_MODULES, en)).toBeNull();
    expect(interfaceHint(modules, 'c', ja)).toBe(ja('awayPublished'));
  });

  it('says it publishes none of the kind, where a module without says it has none', () => {
    const [, group] = awayModuleOptions(awayModules(published, 'goal'), 'goal', en);
    expect(group).toMatchObject({ options: [{ value: 'b' }, { value: 'c', unavailable: 'Publishes no goals' }] });
  });
});

describe('the modules an away element may cite (MX7)', () => {
  it('are every module offered, each with its elements of the kind only, and none for a module without', () => {
    expect(awayModules(choices, 'goal').map((module) => [module.identifier, ids(module.rows)])).toEqual([
      ['Braking', ['BG1', 'BG2']],
      ['Steering', ['CG1']],
    ]);
    expect(awayModules(choices, 'assumption').map((module) => [module.identifier, ids(module.rows)])).toEqual([
      ['Braking', ['BA1']],
      ['Steering', []],
    ]);
    // Each row knows its module, for the Module column of every module's table.
    expect(awayModules(choices, 'goal')[1]!.rows[0]!.module).toEqual({ id: 'c', identifier: 'Steering', file: null });
  });

  it('start on the first module with something to cite, and on every module when none has', () => {
    expect(awayFirstModule(awayModules(choices, 'goal'))).toBe('b');
    const steeringFirst: AwayChoices = { ...choices, modules: [...choices.modules].reverse() };
    expect(awayFirstModule(awayModules(steeringFirst, 'assumption'))).toBe('b');
    expect(awayFirstModule(awayModules(choices, 'justification'))).toBe(ALL_MODULES);
  });

  it('are listed in the select after every module, set apart; one with none of the kind says so and cannot be chosen', () => {
    const [all, group] = awayModuleOptions(awayModules(choices, 'assumption'), 'assumption', en);
    expect(all).toEqual({ value: ALL_MODULES, label: 'All modules', detail: '1 assumption' });
    expect(group).toEqual({
      label: 'Modules',
      options: [
        { value: 'b', label: 'Braking', detail: '1 assumption' },
        { value: 'c', label: 'Steering', unavailable: 'No assumptions' },
      ],
    });
    const [allGoals] = awayModuleOptions(awayModules(choices, 'goal'), 'goal', en);
    expect(allGoals).toMatchObject({ label: 'All modules', detail: '3 goals' });
  });

  it('leave out a module of modules with nothing of its own, whose modules are listed each by itself (MX21 a)', () => {
    const nested: AwayChoices = {
      ...choices,
      modules: [{ id: 's', identifier: 'System', elements: [], interface: false, referenceRefusal: null, referenceContextRefusal: null, holdsModules: true, file: null }, ...choices.modules],
    };
    expect(awayModules(nested, 'goal').map((module) => module.identifier)).toEqual(['Braking', 'Steering']);
    // One that mixes them, as a file may, is listed with its own elements.
    const mixed: AwayChoices = {
      ...choices,
      modules: [{ ...choices.modules[0]!, holdsModules: true, file: null }, ...choices.modules.slice(1)],
    };
    expect(awayModules(mixed, 'goal').map((module) => module.identifier)).toEqual(['Braking', 'Steering']);
  });

  it('include a module with nothing to cite at all, as the core lists a new one, saying so', () => {
    const withEmpty: AwayChoices = { ...choices, modules: [...choices.modules, { id: 'e', identifier: 'Empty', elements: [], interface: false, referenceRefusal: null, referenceContextRefusal: null, holdsModules: false, file: null }] };
    const modules = awayModules(withEmpty, 'goal');
    expect(modules.map((module) => [module.identifier, ids(module.rows)])).toEqual([
      ['Braking', ['BG1', 'BG2']],
      ['Steering', ['CG1']],
      ['Empty', []],
    ]);
    const [, group] = awayModuleOptions(modules, 'goal', en);
    expect(group).toMatchObject({ options: [{ value: 'b' }, { value: 'c' }, { value: 'e', label: 'Empty', unavailable: 'No goals' }] });
    expect(awayFirstModule(modules)).toBe('b');
  });

  it('are listed in Japanese', () => {
    const [all, group] = awayModuleOptions(awayModules(choices, 'assumption'), 'assumption', ja);
    expect(all).toMatchObject({ label: 'すべてのモジュール', detail: '仮定 1 件' });
    expect(group).toMatchObject({ label: 'モジュール一覧', options: [{ detail: '仮定 1 件' }, { unavailable: '仮定なし' }] });
    expect(awayCountText(ja, 'goal', 12, 3)).toBe('ゴール 12 件中 3 件');
  });
});

describe('the elements the table shows', () => {
  const goals = awayModules(choices, 'goal');

  it('are a module’s, or every module’s in order', () => {
    expect(ids(awayModuleRows(goals, 'c'))).toEqual(['CG1']);
    expect(ids(awayModuleRows(goals, ALL_MODULES))).toEqual(['BG1', 'BG2', 'CG1']);
    expect(awayModuleRows(goals, 'gone')).toEqual([]);
  });

  it('are filtered on identifier, name or statement, case and width ignored, across every module', () => {
    const every = awayModuleRows(goals, ALL_MODULES);
    expect(ids(awayFilter(every, 'stop'))).toEqual(['BG2', 'CG1']);
    expect(ids(awayFilter(every, 'emergencystop'))).toEqual(['BG2']);
    expect(ids(awayFilter(every, '\uFF43\uFF47\uFF11'))).toEqual(['CG1']);
    expect(ids(awayFilter(every, '  '))).toEqual(['BG1', 'BG2', 'CG1']);
    // A module's name is not searched: the select chooses the module.
    expect(ids(awayFilter(every, 'Steering'))).toEqual([]);
    expect(ids(awayFilter(awayModuleRows(goals, 'b'), 'stop'))).toEqual(['BG2']);
  });

  it('are counted, and with a filter counted against the whole', () => {
    expect(awayCountText(en, 'goal', 2)).toBe('2 goals');
    expect(awayCountText(en, 'goal', 1)).toBe('1 goal');
    expect(awayCountText(en, 'justification', 12, 3)).toBe('3 of 12 justifications');
    expect(awayCountText(en, 'solution', 1)).toBe('1 solution');
    expect(awayCountText(en, 'context', 2, 1)).toBe('1 of 2 contexts');
    expect(awayCountText(ja, 'solution', 4)).toBe('ソリューション 4 件');
  });
});

describe('an element two modules of a contract publish (#1771)', () => {
  it('has a row for each, apart, naming the module it is chosen in', () => {
    const [braking, ...rest] = choices.modules;
    const modules = awayModules({ ...choices, modules: [braking!, { ...braking!, id: 's', identifier: 'System' }, ...rest] }, 'goal');
    const rows = awayModuleRows(modules, ALL_MODULES);
    expect(rows.map((row) => [row.id, row.element.id, row.module.id])).toEqual([
      ['bg', 'bg', 'b'],
      ['bg2', 'bg2', 'b'],
      ['bg s', 'bg', 's'],
      ['bg2 s', 'bg2', 's'],
      ['cg', 'cg', 'c'],
    ]);
  });
});

describe('how an away element is joined (§1:4.3.8)', () => {
  it('is its kind’s join for an assumption, justification or context, and not chosen', () => {
    expect(awayJoin(choice('assumption', null, null))).toEqual({ asContext: true, choosable: false });
    expect(awayJoin(choice('context', null, null))).toEqual({ asContext: true, choosable: false });
  });

  it('is evidence for a solution, and not chosen (W66)', () => {
    expect(awayJoin(choice('solution', null, null))).toEqual({ asContext: false, choosable: false });
  });

  it('is support or context for a goal, chosen when both are allowed', () => {
    expect(awayJoin(choice('goal', null, null))).toEqual({ asContext: false, choosable: true });
    expect(awayJoin(choice('goal', 'AF-EDIT-012', null))).toEqual({ asContext: true, choosable: false });
    expect(awayJoin(choice('goal', null, 'AF-EDIT-013'))).toEqual({ asContext: false, choosable: false });
  });
});

describe('a module of a linked file (module files plan SF4)', () => {
  const steering = {
    id: 'linked-steering.sacm.xmi#pkg_steering',
    identifier: 'Steering',
    elements: [{ id: 'linked-steering.sacm.xmi#SG2', kind: 'goal' as const, identifier: 'SG2', name: 'LaneKeeping', statement: 'Lane keeping holds the vehicle', nameLanguage: null, statementLanguage: null, refusal: null, contextRefusal: null }],
    interface: true,
    referenceRefusal: 'AF-EDIT-076',
    referenceContextRefusal: 'AF-EDIT-076',
    holdsModules: false,
    file: 'linked-steering.sacm.xmi',
  };
  const linked: AwayChoices = { ...choices, modules: [...choices.modules, steering] };

  it('is listed beside this file’s modules, under its file, and named with it', () => {
    const modules = awayModules(linked, 'goal');
    const options = awayModuleOptions(modules, 'goal', en);
    expect(options.map((option) => option.label)).toEqual(['All modules', 'Modules', 'In linked-steering.sacm.xmi']);
    expect(options[2]).toMatchObject({ options: [{ value: steering.id, label: 'Steering, in linked-steering.sacm.xmi', detail: '1 goal' }] });
    expect(awayModuleOptions(modules, 'goal', ja)[2]?.label).toBe('linked-steering.sacm.xmi 内');
    const rows = awayModuleRows(modules, ALL_MODULES);
    expect(rows.map((row) => awayModuleName(row.module, en))).toEqual(['Braking', 'Braking', 'Steering', 'Steering, in linked-steering.sacm.xmi']);
    // The element is cited by its qualified id, which the core takes as an href.
    expect(awayModuleRows(modules, steering.id).map((row) => row.element.id)).toEqual(['linked-steering.sacm.xmi#SG2']);
  });
});

// #1190 (WCAG 3.1.2): a row's name and statement, each in its own language.
describe('the language of a row', () => {
  const html = (node: ReactNode) => renderToStaticMarkup(createElement(Fragment, null, node));
  const row = { id: 'bg', kind: 'goal' as const, identifier: 'BG1', name: ' Bremsen ', nameLanguage: 'de', statement: 'Braking is safe', statementLanguage: null, refusal: null, contextRefusal: null };
  it("gives the name and the statement each its language, and the dialog's words none", () => {
    expect(html(awayNameCell(row))).toBe('<span lang="de">Bremsen</span>');
    expect(html(awayStatementCell(row, en))).toBe('<span lang="en">Braking is safe</span>');
    expect(html(awayNameCell({ ...row, name: null }))).toBe('');
    expect(html(awayStatementCell({ ...row, statement: null }, en))).toBe('<span class="af-away-none">No statement</span>');
  });
});

// #1217: why Add is unavailable while no row is shown to choose.
describe('why nothing can be added', () => {
  it('is the text no row matches, or that there is none of the kind', () => {
    expect(awayNothingToAdd('goal', ' brake ', en)).toBe('Nothing matches “brake”.');
    expect(awayNothingToAdd('solution', ' ', en)).toBe('No solutions');
    expect(awayNothingToAdd('goal', '', ja)).toBe('ゴールなし');
  });
});

describe('a goal one join of which would close a circle (AF-GSN-025)', () => {
  const goal = { kind: 'goal' as const, refusal: null, contextRefusal: null, described: [] };
  const element = choices.modules[0]!.elements[0]!;
  it('says of each join its own reason, before the one of the goals together', () => {
    expect(awayRefusals(goal, element)).toEqual({ support: null, context: null });
    const contextAlone = { ...element, refusal: 'AF-EDIT-018' };
    expect(awayRefusals(goal, contextAlone)).toEqual({ support: 'AF-EDIT-018', context: null });
    // The only goal there is: no goal of another module may support the node.
    expect(awayRefusals({ ...goal, refusal: 'AF-EDIT-064' }, contextAlone).support).toBe('AF-EDIT-018');
    // And one that supports the node, but is not its context.
    expect(awayRefusals({ ...goal, contextRefusal: 'AF-EDIT-064' }, { ...element, contextRefusal: 'AF-EDIT-018' })).toEqual({ support: null, context: 'AF-EDIT-018' });
    // The node's reason stands for a goal with none of its own.
    expect(awayRefusals({ ...goal, refusal: 'AF-EDIT-077' }, element).support).toBe('AF-EDIT-077');
  });
});
