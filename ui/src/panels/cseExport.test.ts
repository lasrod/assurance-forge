import { describe, expect, it } from 'vitest';
import type { CseClaim, CsePiece, CseSide } from '../core/Core';
import { cseCsv, cseCsvCells } from './cseExport';
import { translate, type Language, type MessageKey } from '../i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');

const side = (identifier: string, statement: string | null, fields: Partial<CseSide> = {}): CseSide => ({
  id: `id_${identifier}`,
  identifier,
  name: null,
  statement,
  nameLanguage: null,
  statementLanguage: 'en',
  ...fields,
});
const ref = (identifier: string) => ({ id: `id_${identifier}`, identifier });

function piece(evidence: string, relationship: string, fields: Partial<CsePiece> = {}): CsePiece {
  return {
    line: { relationship, from: 'id_G2', to: `id_${evidence}` },
    evidence: side(evidence, `${evidence} report`),
    counter: false,
    against: null,
    via: null,
    through: [],
    away: null,
    package: 'pkg',
    defeated: false,
    locations: [],
    ...fields,
  };
}

const sn1 = piece('Sn1', 'AE1', { locations: ['reports/fi.pdf#4.2', 'https://example.org/fi'] });
const sn4 = piece('Sn4', 'I1', { via: ref('S1'), away: { id: 'away', module: 'Braking' }, defeated: true });
const ce2 = piece('CE2', 'K2', { counter: true, against: { relationship: 'AE1', by: [ref('Sn1'), ref('Sn2')], defeated: false, context: false, challenge: false } });
const ce1 = piece('CE1', 'K1', { counter: true, evidence: side('CE1', '=HYPERLINK("http://x")') });
const g2: CseClaim = {
  node: side('G2', 'Loss of steering assist is mitigated.'),
  ofRelationship: false,
  defeated: true,
  module: 'pkg',
  moduleName: 'Steering',
  evidence: [sn1, sn4, ce1, ce2],
  justifications: [
    { node: side('J1', 'Covers the failure modes.'), on: ref('G2') },
    { node: side('J2', 'The agreed hazards.'), on: ref('S1') },
  ],
  acps: [
    {
      claim: 'ACP1',
      label: 'ACP1',
      package: null,
      relationship: 'AE1',
      on: [ref('Sn1')],
      name: 'ACP1',
      statement: 'Every fault is covered.',
      nameLanguage: null,
      statementLanguage: 'en',
    },
  ],
};

describe('the Claims and evidence CSV (CA-5)', () => {
  it('has a line per claim and piece, the claim repeated on each, with the SACM ids', () => {
    expect(cseCsvCells(g2, sn1, t)).toEqual([
      'G2',
      'Loss of steering assist is mitigated.',
      'id_G2',
      'Steering',
      'Yes',
      'Sn1',
      'Sn1 report',
      'id_Sn1',
      'reports/fi.pdf#4.2\nhttps://example.org/fi',
      'Supports',
      '',
      '',
      '',
      'AE1',
      '',
      'ACP1 Every fault is covered.',
      // The Goal's Justification; not the Strategy's, which this piece does not come through.
      'J1 Covers the failure modes.',
    ]);
    const through = cseCsvCells(g2, sn4, t);
    expect(through.slice(9, 17)).toEqual(['Supports', '', 'S1', 'Braking', 'I1', 'Yes', '', 'J1 Covers the failure modes.\nJ2 The agreed hazards.']);
    // Counter evidence: of the claim, or of a support of it.
    expect(cseCsvCells(g2, ce1, t)[10]).toBe('G2');
    expect(cseCsvCells(g2, ce2, t).slice(9, 11)).toEqual(['Challenges', 'the support by Sn1, Sn2']);
    // A challenge of CE2's challenge counters it (GSN v3 §1:6.3.14): neither supports nor challenges G2.
    const ce3 = piece('CE3', 'K3', { counter: true, against: { relationship: 'K2', by: [ref('CE2')], defeated: false, context: false, challenge: true } });
    expect(cseCsvCells(g2, ce3, t).slice(9, 11)).toEqual(['Counters a challenge', 'the challenge by CE2']);
    expect(cseCsvCells(g2, ce3, words('ja')).slice(9, 11)).toEqual(['異議への反論', 'CE2 による異議']);
  });

  it('says a challenge of a context line is against that context', () => {
    const audit = piece('CE9', 'K9', { counter: true, against: { relationship: 'AC1', by: [ref('C1')], defeated: false, context: true, challenge: false } });
    expect(cseCsvCells(g2, audit, t).slice(9, 11)).toEqual(['Challenges', 'the context C1']);
    expect(cseCsvCells(g2, audit, words('ja')).slice(9, 11)).toEqual(['異議', 'コンテキスト C1']);
  });

  it('names a chain of Strategies, the uppermost first, with their Justifications and the ACPs on their inferences', () => {
    // Sn5 under S2 under S1 (a view may draw a Strategy under another): J2 is on S1, ACP9 on S1's inference.
    const sn5 = piece('Sn5', 'I9', { via: ref('S2'), through: [ref('S1')] });
    const chained: CseClaim = {
      ...g2,
      evidence: [sn5],
      acps: [{ ...g2.acps[0], claim: 'ACP9', label: 'ACP9', relationship: 'I1', on: [ref('Sn5')], statement: 'The split is sound.' }],
    };
    expect(cseCsvCells(chained, sn5, t).slice(11, 17)).toEqual(['S1, S2', '', 'I9', '', 'ACP9 The split is sound.', 'J1 Covers the failure modes.\nJ2 The agreed hazards.']);
  });

  it('names a row of a relationship as one', () => {
    const circle: CseClaim = { ...g2, node: side('K9', null), ofRelationship: true, defeated: false, module: null, moduleName: null, justifications: [], acps: [] };
    expect(cseCsvCells(circle, ce2, t).slice(0, 4)).toEqual(['K9', 'a relationship supporting no claim on the diagram', 'id_K9', '']);
  });

  it('starts with a byte order mark and the headers in the interface language, ends lines CRLF, and keeps a formula as text', () => {
    const text = cseCsv([g2], t);
    expect(text.startsWith('\uFEFFClaim identifier,Claim,Claim SACM ID,Module,Claim defeated,Evidence identifier,')).toBe(true);
    const lines = text.slice(1).split('\r\n');
    // The header, four pieces, and the empty after the last line break.
    expect(lines).toHaveLength(6);
    expect(lines[5]).toBe('');
    // OWASP, CSV injection: a cell that would start a formula starts with '.
    expect(text).toContain(`"'=HYPERLINK(""http://x"")"`);
    const japanese = cseCsv([g2], words('ja'));
    expect(japanese.startsWith('\uFEFF主張の識別子,主張,主張の SACM ID,モジュール,')).toBe(true);
    expect(japanese).toContain(',支持,');
  });

  it('follows the order it is given, the table’s sort', () => {
    const g4: CseClaim = { ...g2, node: side('G4', 'Sensor'), evidence: [piece('Sn3', 'AE2')] };
    const ids = (text: string) =>
      text
        .slice(1)
        .split('\r\n')
        .slice(1, -1)
        .map((line) => line.split(',')[0]);
    expect(ids(cseCsv([g4, g2], t))).toEqual(['G4', 'G2', 'G2', 'G2', 'G2']);
  });
});
