import { createElement, Fragment, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { CsePairing } from './core/Core';
import {
  acps,
  awayText,
  chosenPairing,
  claimShown,
  claimText,
  evidenceShown,
  evidenceSideText,
  pairingId,
  shares,
  sharesShown,
  sortedPairings,
  stanceText,
} from './CsePanel';
import { translate, type Language, type MessageKey } from './i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');

const node = (identifier: string) => ({ type: 'node' as const, id: identifier, identifier });

function pairing(evidence: string, claim: string, relationship: string, fields: Partial<CsePairing> = {}): CsePairing {
  return {
    line: { relationship, from: claim, to: evidence },
    evidence: { id: evidence, identifier: evidence, name: null, statement: `${evidence} says`, nameLanguage: null, statementLanguage: 'en' },
    claim: node(claim),
    claimName: null,
    claimStatement: `${claim} says`,
    claimNameLanguage: null,
    claimStatementLanguage: 'en',
    counter: false,
    via: null,
    acps: [],
    package: null,
    away: null,
    defeated: false,
    claimDefeated: false,
    ...fields,
  };
}

// The sample's pairings (crates/af-registers/tests/cse.rs), in short.
const sn1 = pairing('Sn1', 'G2', 'AE1', { acps: [{ claim: 'ACP1', label: 'ACP1' }] });
const sn2 = pairing('Sn2', 'G2', 'AE1', { acps: [{ claim: 'ACP1', label: 'ACP1' }] });
const sn4 = pairing('Sn4', 'G1', 'I1', { line: { relationship: 'I1', from: 'S1', to: 'Sn4' }, via: { id: 'S1', identifier: 'S1' } });
const ce1 = pairing('CE1', 'G2', 'K1', { line: { relationship: 'K1', from: 'CE1', to: 'G2' }, counter: true });
const ce2 = pairing('CE2', 'AE1', 'K2', {
  line: { relationship: 'K2', from: 'CE2', to: 'AE1' },
  counter: true,
  claim: { type: 'line', relationship: 'AE1', from: { id: 'G2', identifier: 'G2' }, to: node('Sn1') },
  claimStatement: null,
});
const all = [sn1, sn2, sn4, ce1, ce2];

describe('what a pairing says (CS5)', () => {
  it('names its claim and its evidence by identifier, then what each says', () => {
    expect(claimText(sn1, t)).toBe('G2 G2 says');
    expect(evidenceSideText(sn1.evidence)).toBe('Sn1 Sn1 says');
    // A name before a statement; neither, the identifier alone.
    expect(evidenceSideText({ id: 'x', identifier: 'Sn7', name: 'Report', statement: 'Long text', nameLanguage: null, statementLanguage: null })).toBe('Sn7 Report');
    expect(evidenceSideText({ id: 'x', identifier: 'Sn7', name: null, statement: null, nameLanguage: null, statementLanguage: null })).toBe('Sn7');
    // A name that is the identifier again says nothing more: the statement.
    expect(evidenceSideText({ id: 'x', identifier: 'Sn7', name: 'Sn7', statement: 'Long text', nameLanguage: null, statementLanguage: null })).toBe('Sn7 Long text');
    // A line claimed is named by its ends, as the Evidence tab names it.
    expect(claimText(ce2, t)).toBe('the line from G2 to Sn1');
  });

  it('says for or against, and through which Strategy (CS2, CS3)', () => {
    expect(stanceText(sn1, t)).toBe('Supports');
    expect(stanceText(sn4, t)).toBe('Supports through S1');
    expect(stanceText(ce1, t)).toBe('Challenges');
    expect(stanceText(sn4, words('ja'))).toBe('S1 を通じて支持');
  });

  it('lists the ACPs of its relationship, and the pairings that share it (CS4)', () => {
    expect(acps(sn1, t)).toBe('ACP1');
    expect(acps(sn4, t)).toBe('');
    expect(shares(sn1, all, t)).toBe('Sn2');
    expect(shares(sn2, all, t)).toBe('Sn1');
    expect(shares(sn4, all, t)).toBe('');
    // One Solution under a Strategy whose inference has two targets: the
    // other pairing is its own evidence, so its claim is named too.
    const toG3 = { ...sn4, claim: node('G3'), claimStatement: 'G3 says' };
    expect(shares(sn4, [sn4, toG3], t)).toBe('Sn4 for G3 G3 says');
  });
});

describe('a pairing through an away solution (MX20)', () => {
  // The modular sample (crates/af-registers/tests/away.rs): BSn1 of the
  // braking module, for its own goal and, through two away solutions, for
  // the vehicle module's G1, one cited through the braking interface.
  const own = pairing('BSn1', 'BG1', 'ev_braking');
  const away = pairing('BSn1', 'G1', 'ev_vehicle', {
    line: { relationship: 'ev_vehicle', from: 'G1', to: 'away_solution' },
    away: { id: 'away_solution', module: 'Braking' },
  });
  const through = pairing('BSn1', 'G1', 'ev_vehicle', {
    line: { relationship: 'ev_vehicle', from: 'G1', to: 'away_solution_interface' },
    away: { id: 'away_solution_interface', module: 'BrakingInterface' },
  });
  const rows = [own, away, through];

  it('is marked as away, from the module its compartment names, in either language', () => {
    expect(awayText(own, t)).toBe('');
    expect(awayText(away, t)).toBe('Away, from Braking');
    expect(awayText(through, words('ja'))).toBe('外部（BrakingInterface から）');
  });

  it('is a row of its own, its line the away solution’s, and names the other away pairing it shares a relationship with', () => {
    expect(new Set(rows.map(pairingId)).size).toBe(3);
    expect(chosenPairing(rows, 'ev_vehicle G1 away_solution_interface')).toBe(pairingId(through));
    expect(shares(away, rows, t)).toBe('BSn1 (away, from BrakingInterface)');
    expect(shares(through, rows, t)).toBe('BSn1 (away, from Braking)');
    expect(shares(own, rows, t)).toBe('');
  });

  it('sorts by its evidence with where it is from', () => {
    const sorted = sortedPairings([through, own, away], { column: 'evidence', direction: 'ascending' }, 'en', t);
    expect(sorted.map((row) => row.line.to)).toEqual(['BSn1', 'away_solution', 'away_solution_interface']);
  });
});

describe('choosing a pairing (CS7)', () => {
  it('is one row per line and claim, and a line selected chooses its first row', () => {
    const toG3 = { ...sn4, claim: node('G3') };
    expect(pairingId(sn4)).not.toBe(pairingId(toG3));
    expect(new Set(all.map(pairingId)).size).toBe(all.length);
    expect(chosenPairing([sn4, toG3], 'I1 S1 Sn4')).toBe(pairingId(sn4));
    expect(chosenPairing(all, 'K2 CE2 AE1')).toBe(pairingId(ce2));
    // A node, or a line no pairing is drawn as, chooses none.
    expect(chosenPairing(all, 'Sn1')).toBeNull();
    expect(chosenPairing(all, 'I2 G1 S1')).toBeNull();
    expect(chosenPairing(all, null)).toBeNull();
  });

  it('keeps the row picked when its line is several pairings, whichever the sort', () => {
    const toG3 = { ...sn4, claim: node('G3') };
    // Picked here: that row, not the first drawn as the line, in either order.
    expect(chosenPairing([sn4, toG3], 'I1 S1 Sn4', pairingId(toG3))).toBe(pairingId(toG3));
    expect(chosenPairing([toG3, sn4], 'I1 S1 Sn4', pairingId(toG3))).toBe(pairingId(toG3));
    // Another line selected since, on the canvas: the row picked is not chosen.
    expect(chosenPairing([sn4, toG3, sn1], 'AE1 G2 Sn1', pairingId(toG3))).toBe(pairingId(sn1));
    expect(chosenPairing([sn4, toG3], 'AE1 G2 Sn1', pairingId(toG3))).toBeNull();
  });
});

describe('sorting the pairings (CS6)', () => {
  it('keeps document order unsorted, and sorts by a column either way', () => {
    expect(sortedPairings(all, null, 'en', t)).toBe(all);
    const byEvidence = sortedPairings(all, { column: 'evidence', direction: 'ascending' }, 'en', t);
    expect(byEvidence.map((row) => row.evidence.identifier)).toEqual(['CE1', 'CE2', 'Sn1', 'Sn2', 'Sn4']);
    // Rows with no ACP go last, whichever the direction.
    const byAcps = sortedPairings(all, { column: 'acps', direction: 'descending' }, 'en', t);
    expect(byAcps.map((row) => row.evidence.identifier)).toEqual(['Sn1', 'Sn2', 'Sn4', 'CE1', 'CE2']);
  });

  it('sorts a defeated relationship after the live ones of its stance (DF10)', () => {
    const lost = pairing('Sn0', 'G2', 'AE0', { defeated: true });
    const live = pairing('Sn9', 'G2', 'AE9');
    const byStance = sortedPairings([lost, live], { column: 'stance', direction: 'ascending' }, 'en', t);
    expect(byStance.map((row) => row.evidence.identifier)).toEqual(['Sn9', 'Sn0']);
    // The stance's words are the same: the cross says the defeat.
    expect(stanceText(lost, t)).toBe(stanceText(live, t));
  });
});

// #1190 (WCAG 3.1.2): what a node says is in its own language; the identifier and the tab's words keep the interface's.
describe('the language of what a pairing says', () => {
  const html = (node: ReactNode) => renderToStaticMarkup(createElement(Fragment, null, node));
  const german = pairing('Sn1', 'G3', 'AE1', {
    evidence: { id: 'Sn1', identifier: 'Sn1', name: 'Bremsprüfung', nameLanguage: 'de', statement: 'Prüfbericht', statementLanguage: 'de' },
    claimName: 'Wet road',
    claimNameLanguage: 'en',
    claimStatement: 'Auf nasser Straße',
    claimStatementLanguage: 'de',
  });
  it('gives the claim and the evidence the language of what each says', () => {
    expect(html(claimShown(german, t))).toBe('<span class="datum-mono">G3</span> <span lang="en">Wet road</span>');
    expect(html(evidenceShown(german.evidence))).toBe('<span class="datum-mono">Sn1</span> <span lang="de">Bremsprüfung</span>');
    // The statement where the name is the identifier again; "" for one in no language.
    const unnamed = pairing('Sn1', 'G3', 'AE1', { claimName: 'G3', claimStatement: 'Nass', claimStatementLanguage: null });
    expect(html(claimShown(unnamed, t))).toBe('<span class="datum-mono">G3</span> <span lang="en">Nass</span>');
  });
  it("gives a claim another row names its language, inside the tab's words", () => {
    const g1 = pairing('Sn4', 'G1', 'I1', { claimStatement: 'Sicher', claimStatementLanguage: 'de' });
    const g2 = pairing('Sn4', 'G2', 'I1', { claimStatement: 'Safe', claimStatementLanguage: 'en' });
    expect(shares(g1, [g1, g2], t)).toBe('Sn4 for G2 Safe');
    expect(html(sharesShown(g1, [g1, g2], t))).toBe('<span>Sn4 for G2 <span lang="en">Safe</span></span>');
    expect(html(sharesShown(g2, [g1, g2], t))).toBe('<span>Sn4 for G1 <span lang="de">Sicher</span></span>');
  });
  it('says every claim one relationship covers, however many', () => {
    const rows = Array.from({ length: 300 }, (_, index) =>
      pairing('Sn4', `G${index}`, 'I1', { claimStatement: `Claim ${index} holds`, claimStatementLanguage: 'en' }),
    );
    const others = rows.slice(1).map((_, at) => `Sn4 for G${at + 1} <span lang="en">Claim ${at + 1} holds</span>`);
    expect(html(sharesShown(rows[0], rows, t))).toBe(`<span>${others.join(', ')}</span>`);
  });
});
