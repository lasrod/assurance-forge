import { describe, expect, it } from 'vitest';
import type { AwayChoice, AwayChoices } from './core/Core';
import { awayJoin, awayModules } from './AwayDialog';
import { awayItems } from './addMenu';
import { translate } from './i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);

const choice = (kind: AwayChoice['kind'], refusal: string | null, contextRefusal: string | null): AwayChoice => ({ kind, refusal, contextRefusal });

const choices: AwayChoices = {
  revision: 3,
  kinds: [choice('goal', null, null), choice('assumption', null, null), choice('justification', 'AF-EDIT-064', 'AF-EDIT-064')],
  modules: [
    {
      id: 'b',
      identifier: 'Braking',
      elements: [
        { id: 'bg', kind: 'goal', identifier: 'BG1', name: null, statement: 'Braking is safe' },
        { id: 'ba', kind: 'assumption', identifier: 'BA1', name: null, statement: null },
      ],
    },
    { id: 'c', identifier: 'Steering', elements: [{ id: 'cg', kind: 'goal', identifier: 'CG1', name: null, statement: null }] },
  ],
};

describe('an away element’s menu items (W60)', () => {
  it('lists the kinds that can be added, joined as their kind or as context, and leaves out the others', () => {
    expect(awayItems(choices.kinds, en).map((item) => item.label)).toEqual(['Add Away Goal…', 'Add Away Assumption…']);
    expect(awayItems([choice('goal', 'AF-EDIT-012', null)], en).map((item) => item.kind)).toEqual(['goal']);
    expect(awayItems([choice('goal', 'AF-EDIT-012', 'AF-EDIT-012')], en)).toEqual([]);
    expect(awayItems(choices.kinds, ja).map((item) => item.label)).toEqual(['外部ゴールを追加…', '外部仮定を追加…']);
  });
});

describe('the modules an away element may cite (MX7)', () => {
  it('are the modules with an element of the kind, each with those elements only', () => {
    expect(awayModules(choices, 'goal').map((module) => [module.identifier, module.elements.map((element) => element.identifier)])).toEqual([
      ['Braking', ['BG1']],
      ['Steering', ['CG1']],
    ]);
    expect(awayModules(choices, 'assumption').map((module) => module.identifier)).toEqual(['Braking']);
    expect(awayModules(choices, 'justification')).toEqual([]);
  });
});

describe('how an away element is joined (§1:4.3.8)', () => {
  it('is its kind’s join for an assumption or justification, and not chosen', () => {
    expect(awayJoin(choice('assumption', null, null))).toEqual({ asContext: true, choosable: false });
  });

  it('is support or context for a goal, chosen when both are allowed', () => {
    expect(awayJoin(choice('goal', null, null))).toEqual({ asContext: false, choosable: true });
    expect(awayJoin(choice('goal', 'AF-EDIT-012', null))).toEqual({ asContext: true, choosable: false });
    expect(awayJoin(choice('goal', null, 'AF-EDIT-013'))).toEqual({ asContext: false, choosable: false });
  });
});
