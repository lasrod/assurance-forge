import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { CseClaim, CsePiece, CseSide } from '../core/Core';
import { acpModule, acpNote, afterSelection, argumentText, chosenClaim, claimShown, claimTarget, claimText, countText, counts, justificationNote, names, pieceNote, rowModule, sortedClaims } from './CsePanel';
import { translate, type Language, type MessageKey } from '../i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');
const ja = words('ja');

const side = (identifier: string, fields: Partial<CseSide> = {}): CseSide => ({
  id: identifier,
  identifier,
  name: null,
  statement: `${identifier} says`,
  nameLanguage: null,
  statementLanguage: 'en',
  ...fields,
});
const ref = (identifier: string) => ({ id: identifier, identifier });

function piece(evidence: string, line: [string, string, string], fields: Partial<CsePiece> = {}): CsePiece {
  const [relationship, from, to] = line;
  return {
    line: { relationship, from, to },
    evidence: side(evidence),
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

function claim(identifier: string, evidence: CsePiece[], fields: Partial<CseClaim> = {}): CseClaim {
  return {
    node: side(identifier),
    ofRelationship: false,
    defeated: false,
    module: 'pkg',
    moduleName: 'Argument',
    evidence,
    justifications: [],
    acps: [],
    ...fields,
  };
}

// The sample's claims (crates/af-registers/tests/cse.rs), in short.
const sn1 = piece('Sn1', ['AE1', 'G2', 'Sn1']);
const sn2 = piece('Sn2', ['AE1', 'G2', 'Sn2']);
const ce1 = piece('CE1', ['K1', 'CE1', 'G2'], { counter: true });
const ce2 = piece('CE2', ['K2', 'CE2', 'AE1'], { counter: true, against: { relationship: 'AE1', by: [ref('Sn1'), ref('Sn2')], defeated: false, context: false, challenge: false } });
const sn4 = piece('Sn4', ['I1', 'S1', 'Sn4'], { via: ref('S1') });
const g1 = claim('G1', [sn4], { justifications: [{ node: side('J2'), on: ref('S1') }] });
const g2 = claim('G2', [sn1, sn2, ce1, ce2], {
  justifications: [{ node: side('J1'), on: ref('G2') }],
  acps: [
    {
      claim: 'ACP1',
      label: 'ACP1',
      package: null,
      relationship: 'AE1',
      on: [ref('Sn1'), ref('Sn2')],
      name: 'ACP1',
      statement: 'Covers every fault',
      nameLanguage: null,
      statementLanguage: 'en',
    },
  ],
});
const g4 = claim('G4', [piece('Sn3', ['AE2', 'G4', 'Sn3'])]);
const all = [g1, g2, g4];

describe('a row is a claim with its evidence (CA-2)', () => {
  it('counts the lines for and against it', () => {
    expect(counts(g2)).toEqual({ for: 2, against: 2 });
    expect(counts(g1)).toEqual({ for: 1, against: 0 });
    expect(countText(all, t)).toBe('3 claims, 6 pieces of evidence');
    expect(countText([g4], t)).toBe('1 claim, 1 piece of evidence');
    expect(countText(all, ja)).toBe('主張 3 件、証拠 6 件');
  });

  it('says beside each piece its Strategy, where it is cited from and what it challenges', () => {
    expect(pieceNote(g2, sn1, t)).toBe('');
    expect(pieceNote(g1, sn4, t)).toBe('through\u00A0S1');
    // A Strategy under another: the uppermost first.
    expect(pieceNote(g1, { ...sn4, via: ref('S2'), through: [ref('S1')] }, t)).toBe('through\u00a0S1, S2');
    expect(pieceNote(g2, ce1, t)).toBe('against\u00A0G2');
    // The identifiers break between them as words do: in DATUM's list a wrapped line stays in the item's text column (#1444).
    expect(pieceNote(g2, ce2, t)).toBe('against the support by\u00A0Sn1, Sn2');
    const away = piece('BSn1', ['ev', 'G1', 'away_solution'], { away: { id: 'away_solution', module: 'Braking' } });
    expect(pieceNote(g1, away, t)).toBe('away, from\u00A0Braking');
    expect(pieceNote(g2, ce2, ja)).toBe('Sn1、Sn2 による支持への異議');
    // A relationship the diagram does not draw has no pieces to name.
    const undrawn = { ...ce2, against: { relationship: 'R9', by: [], defeated: false, context: false, challenge: false } };
    expect(pieceNote(g2, undrawn, t)).toBe('against a support the diagram does not draw');
  });

  it('names the claim by its identifier, then what it says', () => {
    expect(claimText(g2, t)).toBe('G2 G2 says');
    const html = (node: ReactNode) => renderToStaticMarkup(createElement(Fragment, null, node));
    // #1190: what it says in its own language; the identifier in the interface's.
    const german = claim('G3', [], { node: side('G3', { statement: 'Auf nasser Straße', statementLanguage: 'de' }) });
    expect(html(claimShown(german, t))).toBe('<span class="datum-mono">G3</span> <span lang="de">Auf nasser Straße</span>');
  });
});

describe('a challenge of a context line (GSN v3 Table 1:6-2)', () => {
  it('says it is against a context, not a support', () => {
    const audit = piece('CE9', ['K9', 'CE9', 'AC1'], { counter: true, against: { relationship: 'AC1', by: [ref('C1')], defeated: false, context: true, challenge: false } });
    expect(pieceNote(g1, audit, t)).toBe('against the context\u00a0C1');
    expect(pieceNote(g1, audit, ja)).toBe('コンテキスト C1 への異議');
    const undrawn = { ...audit, against: { ...audit.against!, by: [] } };
    expect(pieceNote(g1, undrawn, t)).toBe('against a context the diagram does not draw');
    expect(counts(claim('G1', [sn4, audit]))).toEqual({ for: 1, against: 1 });
  });
});

describe('a line several claims rest on', () => {
  it('is a piece of each of their rows, and the bar counts it once', () => {
    // A challenge of a line through a Strategy under a Strategy under two Goals.
    const ce = piece('CE9', ['K9', 'CE9', 'I2'], { counter: true, against: { relationship: 'I2', by: [ref('Sn4')], defeated: false, context: false, challenge: false } });
    const left = claim('G1', [sn4, ce]);
    const right = claim('G9', [ce]);
    expect(countText([left, right], t)).toBe('2 claims, 2 pieces of evidence');
    expect(counts(right)).toEqual({ for: 0, against: 1 });
  });
});

describe('where a row is shown in a case with modules (CA-4)', () => {
  it('is its claim\'s module, else its evidence\'s, never the whole case', () => {
    expect(rowModule(g2)).toBe('pkg');
    const own = piece('CE1', ['K8', 'CE1', 'K9'], { counter: true, package: 'pkg_braking' });
    const away = piece('BSn1', ['K7', 'away', 'K9'], { counter: true, package: 'pkg_vehicle', away: { id: 'away', module: 'Vehicle' } });
    const relationshipRow = claim('K9', [away, own], { ofRelationship: true, module: null, moduleName: null });
    expect(rowModule(relationshipRow)).toBe('pkg_braking');
    expect(rowModule(claim('K9', [away], { ofRelationship: true, module: null }))).toBeNull();
  });

  it('opens an ACP in its row\'s module, unless its confidence argument has a package of its own', () => {
    const acp = g2.acps[0];
    expect(acpModule(g2, acp)).toBe('pkg');
    expect(acpModule(g2, { ...acp, package: 'pkg_confidence' })).toBeNull();
    expect(acpModule(claim('K9', [], { ofRelationship: true, module: null }), acp)).toBeNull();
  });
});

describe('a defeated line (DF4, DF10)', () => {
  it('is listed, and counted neither for nor against', () => {
    // G6's only support is defeated: nothing for it.
    const g6 = claim('G6', [piece('Sn1', ['E1', 'G6', 'Sn1'], { defeated: true })]);
    expect(counts(g6)).toEqual({ for: 0, against: 0 });
    expect(countText([g6], t)).toBe('1 claim, 1 piece of evidence');
    const defeatedChallenge = { ...ce1, defeated: true };
    expect(counts(claim('G2', [sn1, defeatedChallenge, ce2]))).toEqual({ for: 1, against: 1 });
    // A challenge that defeated the support it is against still counts against.
    const succeeded = { ...ce2, against: { ...ce2.against!, defeated: true } };
    expect(counts(claim('G2', [sn1, succeeded]))).toEqual({ for: 1, against: 1 });
    // Sorting by For ranks it after a claim with live evidence.
    const byFor = sortedClaims([g6, g4], { column: 'for', direction: 'descending' }, 'en', t);
    expect(byFor.map((row) => row.node.identifier)).toEqual(['G4', 'G6']);
  });
});

describe('a challenge of a challenge (GSN v3 §1:6.3.14)', () => {
  // CE3 challenges K2, CE2's challenge of the support by Sn1 and Sn2.
  const ce3 = piece('CE3', ['K3', 'CE3', 'K2'], { counter: true, against: { relationship: 'K2', by: [ref('CE2')], defeated: false, context: false, challenge: true } });
  const countered = claim('G2', [sn1, sn2, ce1, ce2, ce3]);

  it('counters it, and so is counted neither for nor against the claim', () => {
    expect(counts(countered)).toEqual({ for: 2, against: 2 });
    expect(countText([countered], t)).toBe('1 claim, 5 pieces of evidence');
  });

  it('says which challenge it counters', () => {
    expect(pieceNote(countered, ce3, t)).toBe('against the challenge by\u00a0CE2');
    expect(pieceNote(countered, ce3, ja)).toBe('CE2 による異議への反論');
    const undrawn = { ...ce3, against: { relationship: 'K9', by: [], defeated: false, context: false, challenge: true } };
    expect(pieceNote(countered, undrawn, t)).toBe('against a challenge the diagram does not draw');
  });
});

describe('a row of a relationship (#1330)', () => {
  // Counter evidence in a chain of challenges that comes back on itself: no node is its claim.
  const circle = claim('K9', [piece('CE1', ['K8', 'CE1', 'K9'], { counter: true, against: { relationship: 'K9', by: [ref('Sn9')], defeated: false, context: false, challenge: true } })], {
    node: side('K9', { statement: null, statementLanguage: null }),
    ofRelationship: true,
    module: null,
    moduleName: null,
  });

  it('says it is a relationship, and choosing it selects its first line', () => {
    expect(claimText(circle, t)).toBe('K9 a relationship supporting no claim on the diagram');
    expect(claimTarget(circle)).toBe('K8 CE1 K9');
    expect(claimTarget(g2)).toBe('G2');
    expect(chosenClaim([g2, circle], 'K8 CE1 K9', 'K9')).toBe('K9');
  });
});

describe('its argument (CA-3)', () => {
  it('lists the Justifications, then the ACPs, each with what it is on', () => {
    expect(justificationNote(g1.justifications[0], t)).toBe('on S1');
    expect(acpNote(g2.acps[0], t)).toBe('on Sn1, Sn2');
    expect(argumentText(g2, t)).toBe('J1 on G2, ACP1 on Sn1, Sn2');
    expect(argumentText(g4, t)).toBe('');
  });
});

describe('choosing a row (CA-4)', () => {
  it('is chosen by its claim, or one of its evidence lines, selected on the diagram', () => {
    expect(chosenClaim(all, 'G2')).toBe('G2');
    expect(chosenClaim(all, 'AE1 G2 Sn1')).toBe('G2');
    expect(chosenClaim(all, 'K2 CE2 AE1')).toBe('G2');
    expect(chosenClaim(all, 'I1 S1 Sn4')).toBe('G1');
    // A Solution alone chooses none: it can support several claims.
    expect(chosenClaim(all, 'Sn1')).toBeNull();
    // Anything else, or nothing, clears the choice.
    expect(chosenClaim(all, 'C1')).toBeNull();
    expect(chosenClaim(all, null)).toBeNull();
  });

  it('stays chosen while what is selected is something it names', () => {
    for (const selected of ['G2', 'Sn1', 'AE1 G2 Sn1', 'CE2', 'J1', 'ACP1']) expect(chosenClaim(all, selected, 'G2')).toBe('G2');
    expect(names(g1, 'S1')).toBe(true);
    // Another claim selected since, on the diagram: that claim's row.
    expect(chosenClaim(all, 'G4', 'G2')).toBe('G4');
    expect(chosenClaim(all, 'C1', 'G2')).toBeNull();
    // A piece in two rows (a Strategy with two targets) keeps the row picked, whichever the sort.
    const g3 = claim('G3', [sn4]);
    expect(chosenClaim([g1, g3], 'I1 S1 Sn4', 'G3')).toBe('G3');
    expect(chosenClaim([g3, g1], 'I1 S1 Sn4', 'G1')).toBe('G1');
    expect(chosenClaim([g1, g3], 'I1 S1 Sn4')).toBe('G1');
  });
});

describe('bringing a row into view', () => {
  it('does not scroll to what the tab asked for, and forgets the ask once anything else is selected', () => {
    // G2's row chosen here: G2 selected, already in view.
    expect(afterSelection('G2', 'G2')).toEqual({ scroll: false, kept: 'G2' });
    // G4 selected on the diagram: its row is brought into view, and the ask is forgotten.
    expect(afterSelection('G2', 'G4')).toEqual({ scroll: true, kept: null });
    // G2 selected again from the Navigator, the table scrolled away since: brought into view.
    expect(afterSelection(null, 'G2')).toEqual({ scroll: true, kept: null });
    // Nothing selected: nothing to scroll to, nothing asked.
    expect(afterSelection('G2', null)).toEqual({ scroll: false, kept: null });
  });
});

describe('sorting the claims', () => {
  it('keeps the view order unsorted, and sorts by a column either way', () => {
    expect(sortedClaims(all, null, 'en', t)).toBe(all);
    const byFor = sortedClaims(all, { column: 'for', direction: 'descending' }, 'en', t);
    expect(byFor.map((row) => row.node.identifier)).toEqual(['G2', 'G1', 'G4']);
    const byAgainst = sortedClaims(all, { column: 'against', direction: 'descending' }, 'en', t);
    expect(byAgainst.map((row) => row.node.identifier)).toEqual(['G2', 'G1', 'G4']);
    // A claim with no argument goes last, whichever the direction.
    const byArgument = sortedClaims(all, { column: 'argument', direction: 'descending' }, 'en', t);
    expect(byArgument.map((row) => row.node.identifier)).toEqual(['G1', 'G2', 'G4']);
    const many = claim('G9', Array.from({ length: 10 }, (_, index) => piece(`Sn${index}`, ['AE9', 'G9', `Sn${index}`])));
    // Counts sort as numbers: 10 after 2.
    const byCount = sortedClaims([many, g2], { column: 'for', direction: 'ascending' }, 'en', t);
    expect(byCount.map((row) => row.node.identifier)).toEqual(['G2', 'G9']);
  });

  it('sorts by module', () => {
    const braking = claim('BG1', [], { moduleName: 'Braking' });
    const vehicle = claim('G1', [], { moduleName: 'Vehicle' });
    const sorted = sortedClaims([vehicle, braking], { column: 'module', direction: 'ascending' }, 'en', t);
    expect(sorted.map((row) => row.node.identifier)).toEqual(['BG1', 'G1']);
  });
});
