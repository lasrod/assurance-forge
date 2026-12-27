import { describe, expect, it } from 'vitest';
import type { AcpChoice, AcpGoal, AddChoice, ElementDetails, ElementKind, HeldLine, RemovalCiter } from '../core/Core';
import { acpGoalItems, acpItems, addItems, awaySubItems, challengeSubItems, citerNames, firstAddItems, moreAddItems, contractOffered, heldAddItems, heldReason, heldText, reasonPhrase, publicOffered, refusalText } from './addMenu';
import { translate } from '../i18n/messages';

const en = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('en', key, values);
const ja = (key: Parameters<typeof translate>[1], values?: Record<string, string | number>) => translate('ja', key, values);
const KINDS: ElementKind[] = ['goal', 'strategy', 'solution', 'context', 'assumption', 'justification'];
const choices = (refusal: (kind: ElementKind) => string | null): AddChoice[] =>
  KINDS.map((kind) => ({ kind, refusal: refusal(kind), develops: false, described: [], held: null }));

describe('the add menu', () => {
  it('lists the kinds that can be added, in the standard’s order, with no notes', () => {
    const items = addItems(choices(() => null), en);
    expect(items.map((item) => item.label)).toEqual([
      'Add Goal',
      'Add Strategy',
      'Add Solution',
      'Add Context',
      'Add Assumption',
      'Add Justification',
    ]);
    expect(items.every((item) => Object.keys(item).sort().join() === 'kind,label')).toBe(true);
  });

  it('leaves out what cannot be added: under a Strategy, a Strategy and a Solution', () => {
    const items = addItems(
      choices((kind) => (kind === 'strategy' || kind === 'solution' ? 'AF-EDIT-003' : null)),
      en,
    );
    expect(items.map((item) => item.kind)).toEqual(['goal', 'context', 'assumption', 'justification']);
    expect(addItems(choices(() => 'AF-EDIT-001'), en)).toEqual([]);
  });

  it('words every code in both languages, and leaves an unknown one as it is', () => {
    // To the last code the core sends: AF-EDIT-047 (W44), AF-TERM-014 (W110), AF-EVID-009 (W53);
    // and AF-EDIT-089, what XMI metadata names (#799); AF-EDIT-094 to 105, a pattern's use (T4);
    // AF-EDIT-106 to 108, its copy's removal (T5).
    const codes = [
      ...Array.from({ length: 47 }, (_, n) => `AF-EDIT-${String(n + 1).padStart(3, '0')}`),
      'AF-EDIT-089',
      // AF-EDIT-099, a ball under a solid ball, retired by T7.
      ...Array.from({ length: 15 }, (_, n) => `AF-EDIT-${String(n + 94).padStart(3, '0')}`).filter((code) => code !== 'AF-EDIT-099'),
      ...Array.from({ length: 14 }, (_, n) => `AF-TERM-${String(n + 1).padStart(3, '0')}`),
      ...Array.from({ length: 10 }, (_, n) => `AF-EVID-${String(n + 1).padStart(3, '0')}`),
    ];
    for (const code of codes) {
      expect(refusalText(code, 'goal', en)).not.toBe(code);
      expect(refusalText(code, 'goal', ja)).not.toBe(code);
    }
    expect(refusalText('AF-EDIT-999', null, en)).toBe('AF-EDIT-999');
    expect(refusalText('AF-TERM-099', null, en)).toBe('AF-TERM-099');
    expect(refusalText('AF-EVID-099', null, en)).toBe('AF-EVID-099');
    expect(addItems(choices(() => null), ja)[0].label).toBe('ゴールを追加');
  });

  it('names the away elements a removal is refused for, telling apart two that would read the same (W63)', () => {
    const citer = (id: string, module: string): RemovalCiter => ({ id, kind: 'solution', identifier: 'BSn1', module });
    // Two of one module citing one element: the same identifier and module.
    const twins = [citer('away_solution', 'Vehicle'), citer('away_solution_interface', 'Vehicle')];
    expect(citerNames(twins, en)).toBe('BSn1 (Vehicle, SACM ID away_solution), BSn1 (Vehicle, SACM ID away_solution_interface)');
    expect(citerNames(twins, ja)).toBe('BSn1 (Vehicle、SACM ID away_solution)、BSn1 (Vehicle、SACM ID away_solution_interface)');
    // Apart already: each by its identifier and module alone.
    expect(citerNames([citer('a1', 'Vehicle'), citer('a2', 'Steering')], en)).toBe('BSn1 (Vehicle), BSn1 (Steering)');
    expect(citerNames([], en)).toBe('');
    expect(refusalText('AF-EDIT-068', null, en, citerNames(twins, en))).toBe(
      'Away elements cite it or what goes with it: BSn1 (Vehicle, SACM ID away_solution), BSn1 (Vehicle, SACM ID away_solution_interface). Remove them first.',
    );
  });
});

describe('a node menu, grouped (#1450)', () => {
  it('offers the four core kinds first and the rest under Add, by their kind alone', () => {
    const all = choices(() => null);
    expect(firstAddItems(all, en).map((item) => item.label)).toEqual(['Add Goal', 'Add Strategy', 'Add Solution', 'Add Context']);
    expect(moreAddItems(all, en).map((item) => item.label)).toEqual(['Assumption', 'Justification']);
    expect(moreAddItems(all, ja).map((item) => item.label)).toEqual([ja('kindAssumption'), ja('kindJustification')]);
    // What cannot be added is in neither.
    const underStrategy = choices((kind) => (kind === 'strategy' || kind === 'solution' || kind === 'justification' ? 'AF-EDIT-003' : null));
    expect(firstAddItems(underStrategy, en).map((item) => item.kind)).toEqual(['goal', 'context']);
    expect(moreAddItems(underStrategy, en).map((item) => item.kind)).toEqual(['assumption']);
  });

  it('names the away kinds and the challenges without Add', () => {
    expect(awaySubItems([{ kind: 'goal', refusal: null, contextRefusal: null }, { kind: 'context', refusal: null, contextRefusal: null }] as never, en).map((item) => item.label)).toEqual(['Away Goal…', 'Away Context…']);
    const challenges: AddChoice[] = (['goal', 'solution'] as ElementKind[]).map((kind) => ({ kind, refusal: null, develops: false, described: [], held: null }));
    expect(challengeSubItems(challenges, en).map((item) => item.label)).toEqual(['Counter Goal', 'Counter Evidence']);
    expect(challengeSubItems(challenges, ja).map((item) => item.label)).toEqual(['反論ゴール', '反証']);
  });
});

describe('a node menu’s public item (W67, MX16)', () => {
  const details = (isPublic: boolean, publicRefusal: string | null, publicCitedBy: RemovalCiter[] = []) =>
    ({ id: 'BG1', identifier: 'BG1', acpDescription: false, public: isPublic, publicRefusal, publicCitedBy }) as unknown as ElementDetails;
  const citedBy: RemovalCiter[] = [{ id: 'away_through', kind: 'assumption', identifier: 'BA1', module: 'Vehicle' }];

  it('offers to make public what an away element may repeat, and to clear the mark of what is public', () => {
    expect(publicOffered(details(false, null), 2)).toEqual({ isPublic: false, identifier: 'BG1', refusal: null, citedBy: [], narrowing: null, widening: null });
    expect(publicOffered(details(true, null), 2)).toEqual({ isPublic: true, identifier: 'BG1', refusal: null, citedBy: [], narrowing: null, widening: null });
  });

  it('carries what the first mark narrows and what clearing the last shares again (MX16)', () => {
    const narrowing = { module: 'Steering', affected: [{ id: 'away_steering', kind: 'goal', identifier: 'SG1', module: 'Vehicle' }], references: [] };
    const offered = publicOffered({ ...details(false, null), publicNarrowing: narrowing } as ElementDetails, 2);
    expect(offered?.narrowing).toEqual(narrowing);
    expect(publicOffered({ ...details(true, null), publicWidening: 'Steering' } as ElementDetails, 2)?.widening).toBe('Steering');
  });

  it('offers nothing for what is not published at all, and says why where the user would ask', () => {
    for (const code of ['AF-EDIT-070', 'AF-EDIT-002', 'AF-EDIT-005', 'AF-EDIT-011']) expect(publicOffered(details(false, code), 2)).toBeNull();
    expect(publicOffered(null, 2)).toBeNull();
    // One module: nothing could cite it, so it is not offered; a mark the
    // file gave is still offered to clear.
    expect(publicOffered(details(false, null), 1)).toBeNull();
    expect(publicOffered(details(true, null), 1)?.isPublic).toBe(true);
    // Several interfaces: offered, unavailable, saying so.
    expect(publicOffered(details(false, 'AF-EDIT-071'), 2)?.refusal).toBe('AF-EDIT-071');
    // Cited through the interface: offered, unavailable, naming the citers.
    const cited = publicOffered(details(true, 'AF-EDIT-072', citedBy), 2);
    expect(cited?.refusal).toBe('AF-EDIT-072');
    expect(refusalText('AF-EDIT-072', 'goal', en, citerNames(cited!.citedBy, en))).toBe('Cited by BA1 (Vehicle)');
    expect(refusalText('AF-EDIT-072', 'goal', ja, citerNames(cited!.citedBy, ja))).toContain('BA1 (Vehicle)');
    // Without names, the code's own words.
    expect(refusalText('AF-EDIT-072', 'goal', en)).toBe('Away elements cite it through its module’s interface: remove them first.');
  });
});

describe('the reason of an unavailable menu item or control (UT4, UT5)', () => {
  it('is a phrase where the code has one, in either language', () => {
    expect(reasonPhrase('AF-EDIT-061', null, en)).toBe('Not empty');
    expect(reasonPhrase('AF-EDIT-062', null, en)).toBe('In use');
    expect(reasonPhrase('AF-EDIT-063', null, en)).toBe('The only module');
    expect(reasonPhrase('AF-EDIT-054', null, en)).toBe('Under several parents');
    expect(reasonPhrase('AF-EDIT-071', 'goal', en)).toBe('Its module has several interfaces');
    expect(reasonPhrase('AF-EDIT-061', null, ja)).toBe('空ではありません');
    // A pattern's copy an instance names (W82).
    expect(reasonPhrase('AF-EDIT-106', null, en)).toBe('Instances use it');
    expect(reasonPhrase('AF-EDIT-106', null, ja)).toBe('インスタンスが使っています');
    expect(reasonPhrase('AF-EDIT-108', null, en)).toBe('Holds what is not read');
    expect(reasonPhrase('AF-EDIT-108', null, ja)).toBe('読み取らない内容を含みます');
    // DF5: a Strategy's inference is marked on the line into it.
    expect(reasonPhrase('AF-EDIT-117', 'solution', en)).toBe('SACM 2.3 cannot hold its defeat');
    expect(reasonPhrase('AF-EDIT-117', 'strategy', en)).toBe('On the line into the Strategy');
    expect(reasonPhrase('AF-EDIT-117', 'strategy', ja)).toBe('戦略へ入る線に付けます');
  });

  it('is the code’s words where it has none, naming the away elements that cite it', () => {
    expect(reasonPhrase('AF-EDIT-072', 'goal', en, 'BA1 (Vehicle), BA1 (Steering)')).toBe('Cited by BA1 (Vehicle), BA1 (Steering)');
    expect(reasonPhrase('AF-EDIT-069', null, en)).toBe('Pattern notation is added in a pattern file. In a case it is only removed.');
    expect(reasonPhrase('NOT-A-CODE', null, en)).toBe('NOT-A-CODE');
  });
});

describe('a node menu’s to-be-supported-by-contract item (W70, MX18)', () => {
  const details = (kind: string, supportedByContract: boolean, supportedByContractRefusal: string | null, undeveloped = false) =>
    ({ id: 'G2', identifier: 'G2', kind, acpDescription: false, undeveloped, supportedByContract, supportedByContractRefusal }) as unknown as ElementDetails;

  it('offers to mark a goal that can be, saying whether it replaces the undeveloped mark, and to clear a marked one', () => {
    expect(contractOffered(details('goal', false, null))).toEqual({ marked: false, identifier: 'G2', undeveloped: false });
    expect(contractOffered(details('goal', false, null, true))).toEqual({ marked: false, identifier: 'G2', undeveloped: true });
    expect(contractOffered(details('goal', true, null))).toEqual({ marked: true, identifier: 'G2', undeveloped: false });
  });

  it('offers nothing where the core refuses it: a supported, away or counter goal, or another kind', () => {
    for (const code of ['AF-EDIT-077', 'AF-EDIT-067', 'AF-EDIT-078']) expect(contractOffered(details('goal', false, code))).toBeNull();
    expect(contractOffered(details('strategy', false, 'AF-EDIT-078'))).toBeNull();
    expect(contractOffered({ ...details('goal', false, null), acpDescription: true } as unknown as ElementDetails)).toBeNull();
    expect(contractOffered(null)).toBeNull();
  });

  it('words the refusals in both languages', () => {
    expect(refusalText('AF-EDIT-077', 'goal', en)).toBe('A goal to be supported by contract has no support in its own module: clear the mark first to develop it here.');
    expect(refusalText('AF-EDIT-078', 'goal', ja)).toBe('契約による支持予定にできるのはゴールだけで、反論ゴールはできません。');
  });
});

describe('the line menu’s ACP items', () => {
  const kinds = (refusal: string | null): AcpChoice[] =>
    (['description', 'localGoal', 'argument'] as const).map((kind) => ({ kind, refusal: kind === 'localGoal' ? refusal : null }));

  it('offers a goal in this module between a description and a confidence argument (A9), in both languages', () => {
    expect(acpItems(kinds(null), en).map((item) => [item.kind, item.label])).toEqual([
      ['description', 'Add ACP with Description'],
      ['localGoal', 'Add ACP with Goal in This Module'],
      ['argument', 'Add ACP with Confidence Argument'],
    ]);
    expect(acpItems(kinds(null), ja).map((item) => item.label)).toEqual([
      '説明付きの ACP を追加',
      'このモジュールのゴール付きの ACP を追加',
      '確信論証付きの ACP を追加',
    ]);
  });

  it('leaves out a kind refused there, such as a goal in a package that holds modules', () => {
    expect(acpItems(kinds('AF-EDIT-086'), en).map((item) => item.kind)).toEqual(['description', 'argument']);
  });

  it('links only to the goals the core offers: not one whose argument holds the line', () => {
    const goals: AcpGoal[] = [
      { claim: 'G1', label: 'G1', refusal: 'AF-EDIT-034', references: [] },
      { claim: 'ACP4', label: 'ACP4', refusal: null, references: [] },
      { claim: 'ACP2', label: 'ACP2[Confidence]', refusal: null, references: [] },
    ];
    expect(acpGoalItems(goals)).toEqual([
      { claim: 'ACP4', label: 'ACP4' },
      { claim: 'ACP2', label: 'ACP2[Confidence]' },
    ]);
  });
});

// #940: a change refused for what a line holds names the line, its
// declaration and what the change would do, in place of AF-EDIT-015's words.
describe('a refusal for a declared line', () => {
  const line: HeldLine = { relationship: 'I2', holding: 'assumed', from: 'G4', to: ['G5', 'G6'], hidden: null };

  it('names the line and its declaration, and where it is cleared', () => {
    expect(heldText(line, { kind: 'remove', identifier: 'G6' }, en)).toBe(
      'G4’s line to G5 and G6 is declared assumed: removing G6 would change what is assumed. Select the line to see its declaration and clear it in Element Properties.',
    );
    expect(heldText(line, { kind: 'move', identifier: 'G6' }, ja)).toBe(
      'G4 から G5、G6 への線は「仮定」と宣言されています。G6 を移動すると、仮定されている内容が変わります。線を選択すると、要素のプロパティで宣言を確認して解除できます。',
    );
  });

  it('says what else a line holds, with nothing to clear', () => {
    const abstract: HeldLine = { ...line, holding: 'abstract', to: ['G5', 'G6', 'G7'] };
    expect(heldText(abstract, { kind: 'add' }, en)).toBe('G4’s line to G5, G6 and G7 is abstract, part of a pattern: adding a premise would change it.');
    const described: HeldLine = { ...line, holding: 'described', to: ['G6'] };
    expect(heldText(described, { kind: 'move', identifier: 'G6' }, en)).toBe(
      'G4’s line to G6 has a description written for G4: moving G6 would carry it to another node.',
    );
  });

  it('names the reasoning the diagram does not show at the line, and what it is', () => {
    const reasoned: HeldLine = {
      relationship: 'X1',
      holding: 'reasoning',
      from: 'G1',
      to: ['C1'],
      hidden: { id: 's1', identifier: 'S1', kind: 'strategy' },
    };
    expect(heldText(reasoned, { kind: 'remove', identifier: 'C1' }, en)).toBe(
      'G1’s line to C1 refers to Strategy S1 as its reasoning, which the diagram does not show there: removing C1 would lose that reference.',
    );
    expect(heldText(reasoned, { kind: 'removeLine' }, en)).toBe(
      'G1’s line to C1 refers to Strategy S1 as its reasoning, which the diagram does not show there: removing the line would lose that reference.',
    );
    expect(heldText(reasoned, { kind: 'remove', identifier: 'C1' }, ja)).toBe(
      'G1 から C1 への線は 戦略 S1 を推論（Reasoning）として参照していますが、図ではその線に表示されていません。C1 を削除すると、その参照が失われます。',
    );
    // In a menu, in fewer words.
    expect(heldReason(reasoned, en)).toBe('G1’s line to C1 refers to Strategy S1, not shown there');
    expect(heldReason(reasoned, ja)).toBe('G1 から C1 への線が参照する 戦略 S1 は、その線に表示されていません');
    // What is no GSN element is an element.
    const other: HeldLine = { ...reasoned, hidden: { id: 'x9', identifier: 'x9', kind: null } };
    expect(heldText(other, { kind: 'removeLine' }, en)).toContain('refers to element x9 as its reasoning');
    expect(heldText(other, { kind: 'removeLine' }, ja)).toContain('要素 x9 を');
  });

  it('offers a Goal a declared line refuses unavailable, with why in a few words', () => {
    const refused = choices((kind) => (kind === 'goal' ? 'AF-EDIT-015' : 'AF-EDIT-003')).map((choice) =>
      choice.kind === 'goal' ? { ...choice, held: line } : choice,
    );
    expect(addItems(refused, en)).toEqual([]);
    expect(heldAddItems(refused, en)).toEqual([
      { kind: 'goal', label: 'Add Goal', reason: 'Its line is declared assumed' },
    ]);
    expect(heldAddItems(refused, ja)[0]?.reason).toBe('線が「仮定」と宣言されています');
  });
});
