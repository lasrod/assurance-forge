import { describe, expect, it } from 'vitest';
import { initialLanguage, initialTheme, isExportRefusal, nameList, translate, type Language, type MessageKey } from './messages';

describe('messages', () => {
  it('fills the values in either language', () => {
    const opened = (language: Language) =>
      translate(language, 'opened', { nodes: translate(language, 'countNodes', { count: 8 }), edges: translate(language, 'countEdges', { count: 7 }) });
    expect(opened('en')).toBe('8 nodes, 7 edges');
    expect(opened('ja')).toBe('ノード 8 個、エッジ 7 本');
  });

  it('chooses the language from the address, then the browser', () => {
    expect(initialLanguage('?lang=ja', ['en-GB'])).toBe('ja');
    expect(initialLanguage('', ['ja-JP', 'en'])).toBe('ja');
    expect(initialLanguage('', ['sv'])).toBe('en');
    expect(initialLanguage('?lang=fr', [])).toBe('en');
  });

  it('starts in the choices kept, unless the address asks for others (#2032)', () => {
    expect(initialLanguage('', ['en-GB'], 'ja')).toBe('ja');
    expect(initialLanguage('', ['ja-JP'], 'en')).toBe('en');
    expect(initialLanguage('?lang=en', ['ja-JP'], 'ja')).toBe('en');
    expect(initialTheme('')).toBe('system');
    expect(initialTheme('', 'dark')).toBe('dark');
    expect(initialTheme('?theme=light', 'dark')).toBe('light');
    expect(initialTheme('?theme=blue', 'dark')).toBe('dark');
  });
});

describe('a choice named by its Goal in Japanese (G5-Q1)', () => {
  it('takes no space before the particle that follows it, and a Latin identifier keeps its own', () => {
    const choice = translate('ja', 'choiceName', { identifier: 'G1' });
    expect(choice).toBe('G1 の選択');
    expect(translate('ja', 'multiplicitySetMany', { identifier: choice })).toBe('G1 の選択への線に黒丸（複数）を付けました。');
    expect(translate('ja', 'multiplicitySetMany', { identifier: 'G1' })).toBe('G1 への線に黒丸（複数）を付けました。');
    expect(translate('ja', 'usePatternChoiceFor', { identifier: 'G1', instance: 'overheating' })).toBe('overheating についての G1 の選択');
    expect(translate('en', 'usePatternChoiceFor', { identifier: 'G1', instance: 'overheating' })).toBe('G1’s choice for overheating');
  });
});

describe('isExportRefusal, why an export was refused said in words', () => {
  it('words every export code, the interactive page’s too, and no other', () => {
    for (let n = 1; n <= 11; n++) expect(isExportRefusal(`AF-EXPORT-${String(n).padStart(3, '0')}`), String(n)).toBe(true);
    for (const code of ['AF-SAVE-005', 'AF-SAVE-006', 'AF-SAVE-018', 'AF-REPORT-018']) expect(isExportRefusal(code), code).toBe(true);
    expect(isExportRefusal('AF-SAVE-016')).toBe(false);
    expect(isExportRefusal('AF-EXPORT-999')).toBe(false);
    expect(isExportRefusal('open')).toBe(false);
  });
});

describe('nameList, the name of a dock from its panels', () => {
  const names = (language: Language, keys: MessageKey[]) => nameList(language, keys.map((key) => translate(language, key)));
  const bottom: MessageKey[] = ['problems', 'glossary', 'evidence', 'sccgGuidelines', 'review'];
  const bottomInText: MessageKey[] = ['problemsInText', 'glossaryInText', 'evidenceInText', 'sccgGuidelinesInText', 'reviewInText'];

  it('names every panel as the docks were named before panels could be turned off', () => {
    expect(names('en', ['caseExplorer', 'argumentNavigator'])).toBe('Case Explorer and Argument Navigator');
    expect(names('en', ['caseExplorerInText', 'argumentNavigatorInText'])).toBe('case explorer and argument navigator');
    expect(names('en', bottom)).toBe('Problems, Glossary, Evidence, Guidelines and Review');
    expect(names('en', bottomInText)).toBe('problems, glossary, evidence, guidelines and review');
    expect(names('en', [...bottomInText, 'cseInText'])).toBe('problems, glossary, evidence, guidelines, review, and claims and evidence');
    expect(names('ja', ['caseExplorer', 'argumentNavigator'])).toBe('ケースエクスプローラーと論証ナビゲーター');
    expect(names('ja', bottom)).toBe('問題・用語集・証拠・ガイドライン・レビュー');
    expect(names('ja', [...bottomInText, 'cseInText'])).toBe('問題・用語集・証拠・ガイドライン・レビュー・主張と証拠');
  });

  it('names what is left when panels are off', () => {
    expect(names('en', ['argumentNavigator'])).toBe('Argument Navigator');
    expect(names('en', ['glossary', 'review'])).toBe('Glossary and Review');
    // A name with its own "and" is set apart by a comma, even of two.
    expect(names('en', ['problemsInText', 'cseInText'])).toBe('problems, and claims and evidence');
    expect(names('ja', ['glossary', 'review'])).toBe('用語集とレビュー');
    expect(names('ja', ['problems', 'glossary', 'review'])).toBe('問題・用語集・レビュー');
    expect(names('ja', ['review', 'cse'])).toBe('レビュー・主張と証拠');
    expect(nameList('en', [])).toBe('');
  });
});
