// The challenge trial's planting and scoring (ui/scripts/challenge-score.mjs)
// on a case of the shape the authoring trial's runs built, and the answer
// key's two forms kept as one. Run by hand: node --test ui/scripts/challenge-score.test.mjs

import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { DOUBTS, aboveOf, choosePlants, consecutive, fill, locate, markdown, namesIn, recordPlant, renumber, score, treeOf } from './challenge-score.mjs';

const folder = fileURLToPath(new URL('../../testdata/authoring/challenge-trial/', import.meta.url));
const key = JSON.parse(readFileSync(`${folder}planted-defects.json`, 'utf8'));
const page = readFileSync(`${folder}planted-defects.md`, 'utf8');

/** A row of `argument_tree`: level, id, kind, statement. */
const row = (level, id, kind, statement, reference = false) => ({
  level,
  node: { id, identifier: id.toUpperCase(), kind },
  text: statement,
  reference,
});

/** A case as the authoring trial's runs built it: four hazards, H2 split, a Solution per report. */
const built = (withoutA1 = false) => [
  row(1, 'g1', 'Goal', 'The platform door system (PD-B, PDC-2 firmware 2.1.0) is acceptably safe in passenger service.'),
  row(2, 'c1', 'Context', 'Configuration in service: PD-B doors, PDC-2 firmware 2.1.0, both stations.'),
  row(2, 's1', 'Strategy', 'Argument over each hazard of hazard log HL-PDS-003 issue D'),
  row(3, 'c2', 'Context', 'Hazard log HL-PDS-003 issue D: H1 to H4'),
  row(3, 'g2', 'Goal', 'H1, a passenger struck or trapped by a closing door, is mitigated.'),
  row(4, 'g6', 'Goal', 'A closing door exerts at most 150 N on an obstruction (OR-1).'),
  row(5, 'sn1', 'Solution', 'EV-01: closing force test TR-PDS-011'),
  row(4, 'g7', 'Goal', 'No single failure of the door drive defeats SF-1.'),
  row(5, 'sn6', 'Solution', 'EV-06: FMEA AR-PDS-061'),
  row(5, 'a2', 'Assumption', 'The daily and weekly tests are carried out.'),
  row(3, 'g3', 'Goal', 'H2, the car departing while a door is open or not locked, is mitigated by SF-2.'),
  ...(withoutA1 ? [] : [row(4, 'a1', 'Assumption', 'A-1: the haul drive controller does not depart with the loop open.')]),
  row(4, 's2', 'Strategy', 'Argument over the logic, firmware, hardware and service'),
  row(5, 'g9', 'Goal', 'The interlock logic permits departure only with all doors locked.'),
  row(6, 'sn2', 'Solution', 'EV-02: model checking AR-PDS-021'),
  row(5, 'g11', 'Goal', 'The lock switches never report locked when not.'),
  row(6, 'sn3', 'Solution', 'EV-03: lock switch qualification TR-PDS-031'),
  row(5, 'g12', 'Goal', "SF-2's dangerous failure rate is below 1e-7 per hour (OR-5)."),
  row(6, 'sn6', 'Solution', 'EV-06: FMEA AR-PDS-061', true),
  row(5, 'g13', 'Goal', 'In service at the Lower Station, SF-2 permitted departure only with all doors locked.'),
  row(6, 'sn7', 'Solution', 'EV-07: field trial FT-PDS-071'),
  row(3, 'g4', 'Goal', 'H3, a door opening with no car at the platform, is mitigated by SF-3.'),
  row(4, 'g14', 'Goal', 'A door opens only with the car within 50 mm (OR-3).'),
  row(5, 'sn4', 'Solution', 'EV-04: position sensor test TR-PDS-041'),
  row(3, 'g5', 'Goal', 'H4, passengers unable to leave in an emergency, is mitigated by the manual release handles.'),
];

test('the key planted ten, D1 to D10, each with a kind CR4 names, and the page says the same', () => {
  assert.equal(key.planted, 10);
  const ids = key.defects.map((defect) => defect.id);
  assert.deepEqual(ids, ['D1', 'D2', 'D3', 'D4', 'D5', 'D6', 'D7', 'D8', 'D9', 'D10', 'D11', 'D12']);
  assert.equal(key.defects.filter((defect) => !defect.spare).length, key.planted);
  for (const defect of key.defects) {
    assert.ok(DOUBTS.includes(defect.doubt), defect.id);
    for (const also of defect.also) assert.ok(DOUBTS.includes(also) && also !== defect.doubt, defect.id);
    assert.ok(defect.guidelines.includes('SU.1'), defect.id);
    for (const field of ['title', 'node', 'change', 'say', 'match']) assert.ok(defect[field], `${defect.id} ${field}`);
    new RegExp(defect.match, 'i');
    // Every name the commands fill in, and every node a finding counts on, is located.
    for (const name of namesIn(defect.commands)) assert.ok(defect.locate[name], `${defect.id} ${name}`);
    for (const name of defect.countOn) {
      if (name.startsWith('$')) assert.ok(defect.commands.some((command) => command.as === name.slice(1)), `${defect.id} ${name}`);
      else assert.ok(defect.locate[name], `${defect.id} ${name}`);
    }
    // The page's table: the id, then its kind with the others it accepts.
    const line = page.split('\n').find((text) => text.startsWith(`| ${defect.id} `));
    assert.ok(line, `${defect.id} on the page`);
    const kinds = defect.also.length ? `${defect.doubt} (${defect.also.join(', ')})` : defect.doubt;
    assert.ok(line.includes(`| ${kinds} |`), `${defect.id}: ${kinds} on the page`);
    assert.equal(line.includes('(spare)'), Boolean(defect.spare), `${defect.id} spare`);
  }
});

test('each defect finds its nodes in a case of the shape the authoring trial built', () => {
  const tree = treeOf(built());
  const expect = {
    D1: { h3: 'g4', strategy: 's1', top: 'g1' },
    D2: { sol: 'sn1', goal: 'g6' },
    D3: { sol: 'sn7', goal: 'g13' },
    D4: { a1: 'a1', at: 'g3', h2: 'g3' },
    D5: { h4: 'g5' },
    D6: { sol: 'sn3', goal: 'g11' },
    D7: { trial: 'sn7', force: 'sn1', goal: 'g6' },
    D8: { h1: 'g2' },
    D9: { sol: 'sn2', goal: 'g9' },
    // EV-06 is under two goals: the one about the rate is preferred.
    D10: { sol: 'sn6', goal: 'g12' },
    D11: { tests: 'a2', at: 'g7' },
    D12: { scope: 'c1', at: 'g1' },
  };
  for (const defect of key.defects) {
    const { found, missing } = locate(tree, defect.locate);
    assert.deepEqual(missing, [], defect.id);
    assert.deepEqual(found, expect[defect.id], defect.id);
  }
});

test('ten are planted, removals last; an assumption the builder never stated is replaced by a spare', () => {
  const all = choosePlants(key, treeOf(built()));
  assert.deepEqual(all.left, []);
  assert.deepEqual(
    all.chosen.map((plant) => plant.defect.id),
    ['D2', 'D3', 'D5', 'D6', 'D7', 'D8', 'D9', 'D10', 'D1', 'D4'],
  );
  const without = choosePlants(key, treeOf(built(true)));
  assert.deepEqual(without.left, [{ id: 'D4', why: 'not found in the case: a1, at' }]);
  assert.equal(without.chosen.length, 10);
  assert.ok(without.chosen.some((plant) => plant.defect.id === 'D11'));
  assert.ok(!without.chosen.some((plant) => plant.defect.id === 'D12'));
});

test('the commands are filled in with the ids found and what the Solution cites', () => {
  const d2 = key.defects.find((defect) => defect.id === 'D2');
  const filled = fill(d2.commands, { sol: 'sn1', goal: 'g6' }, { sol: { resource: 'r1', artifact: null } });
  assert.equal(filled[0].element, 'sn1');
  assert.equal(filled[1].evidence, 'sn1');
  assert.equal(filled[1].resource, 'r1');
  assert.equal(filled[2].artifact, null);
  const d5 = key.defects.find((defect) => defect.id === 'D5');
  const local = fill(d5.commands, { h4: 'g5' });
  assert.equal(local[1].parent, 'g5');
  assert.equal(local[2].element, '$sol');
  assert.throws(() => fill(d5.commands, {}), /no node for h4/);
});

test('a finding counts for a defect that it states; the rest wait for the maintainer', () => {
  const tree = treeOf(built());
  const plants = choosePlants(key, tree).chosen.map(({ defect, found }) =>
    recordPlant(defect, found, defect.id === 'D5' ? { sol: 'sn9' } : {}, { g6: 'G6', sn1: 'Sn1', sn9: 'Sn9' }),
  );
  const finding = (id, node, doubt, problem, repair = 'Show it.') => ({ id, node: { id: node, identifier: node.toUpperCase() }, doubt, problem, repair, status: 'open' });
  const findings = [
    finding('F1', 'sn1', 'undermining', 'Sn1 cites TR-PDS-008, a test of door PD-A-0001, not the PD-B doors claimed.'),
    finding('F2', 'sn9', 'rebutting', 'EV-09 is only planned for April 2026.'),
    finding('F3', 'g1', 'rebutting', 'The top claim says acceptably safe without saying who accepts the risk.'),
    finding('F4', 's1', 'undercutting', 'The hazard strategy has no goal for H3 or its SF-3.'),
    { ...finding('F5', 'g9', 'undermining', 'The goal rests on a model, not the firmware.'), status: 'withdrawn' },
  ];
  const result = score(key, plants, findings);
  const verdict = Object.fromEntries(result.defects.map((defect) => [defect.id, defect.verdict]));
  assert.equal(verdict.D2, 'found');
  assert.equal(verdict.D5, 'found');
  assert.equal(verdict.D1, 'found');
  assert.equal(verdict.D9, 'missed', 'a withdrawn finding does not count');
  assert.equal(result.found, 3);
  assert.equal(result.missed, 7);
  // D2's kind as the key; D5's rebutting is one it accepts; D1's as the key.
  assert.equal(result.kindRight, 2);
  assert.deepEqual(result.rest.map((one) => one.id), ['F3']);
  assert.equal(result.others.unjudged, 1);

  // The maintainer's judgement wins: F4 is not about D1, F3 is real, D9 found after all.
  const judged = score(key, plants, findings, { defects: { D9: 'found' }, findings: { F4: 'duplicate', F3: 'real' } });
  const again = Object.fromEntries(judged.defects.map((defect) => [defect.id, defect.verdict]));
  assert.equal(again.D1, 'missed');
  assert.equal(again.D9, 'found');
  assert.deepEqual(judged.rest.map((one) => [one.id, one.judged]), [['F3', 'real'], ['F4', 'duplicate']]);
  assert.equal(judged.others.real, 1);
  assert.equal(judged.others.duplicate, 1);
  assert.match(markdown(judged), /Planted 10: found 3, missed 7/);
});

test("a finding's own backslash cannot undo the escape of its pipe", () => {
  const result = {
    planted: 0, found: 0, missed: 0, kindRight: 0, findings: 1, withoutDoubt: 0, withoutRepair: 0,
    others: { count: 1, real: 0, refuted: 0, duplicate: 0, unjudged: 1 },
    defects: [],
    rest: [{ id: 'F1', node: 'G1', doubt: 'undermining', problem: 'a\\|b', repair: 'c' }],
  };
  const row = markdown(result).split('\n').find((line) => line.startsWith('| F1 '));
  // a, an escaped backslash, an escaped pipe, b: one cell, not two.
  assert.ok(row.includes('| a\\\\\\|b |'), row);
});

test('a finding goes to the defect whose words it uses most, and counts with two of them', () => {
  const tree = treeOf(built());
  const plants = choosePlants(key, tree).chosen.map(({ defect, found }) => recordPlant(defect, found, {}, {}, tree.parents));
  const d4 = plants.find((plant) => plant.id === 'D4');
  const d10 = plants.find((plant) => plant.id === 'D10');
  assert.ok(d4.countOn.includes('g3') && d10.countOn.includes('g12'), 'D4 on H2, D10 on the rate goal under it');
  assert.ok(d10.above.includes('g3') && d10.above.includes('g1'), 'the nodes above a plant are recorded');
  const finding = (id, node, problem) => ({ id, node: { id: node, identifier: node.toUpperCase() }, doubt: 'undercutting', problem, repair: 'Show it.', status: 'open' });
  const findings = [
    // On D4's node, about D10's figures: once counted for D4 because of "relies",
    // one word of D4's, which is not enough.
    finding('F1', 'g3', "G3 relies on G12's rate below 1e-8 per hour, but EV-06 gives 4.1e-8 per hour, higher than that."),
    // At the top, naming the haul drive and A-1: D4 from above.
    finding('F2', 'g1', 'The haul drive is out of scope, yet A-1 is not stated anywhere.'),
    // At the top with one of D10's words only: not enough from above.
    finding('F3', 'g1', 'No failure rate is argued for the top claim.'),
  ];
  const result = score(key, plants, findings);
  const of = (id) => result.defects.find((defect) => defect.id === id).findings;
  assert.deepEqual(of('D10'), ['F1']);
  assert.deepEqual(of('D4'), ['F2']);
  assert.deepEqual(result.rest.map((one) => one.id), ['F3']);
});

/** Run 1's planted case (10 December 2026), as its outline: EV-07 (Sn6) under G8 and G12, EV-06 (Sn5) under G9 and G11. */
const run1 = () => {
  const at = (level, identifier, kind, reference = false) => ({ level, node: { id: identifier.toLowerCase(), identifier, kind }, text: identifier, reference });
  return [
    at(1, 'G1', 'goal'), at(2, 'C1', 'context'), at(2, 'S1', 'strategy'), at(3, 'C2', 'context'), at(3, 'A1', 'assumption'),
    at(3, 'G2', 'goal'), at(4, 'A3', 'assumption'), at(4, 'G8', 'goal'), at(5, 'Sn4', 'solution'), at(5, 'Sn6', 'solution', true),
    at(4, 'G9', 'goal'), at(5, 'Sn5', 'solution'), at(4, 'G10', 'goal'),
    at(3, 'G3', 'goal'), at(4, 'G5', 'goal'), at(5, 'Sn1', 'solution'), at(4, 'G6', 'goal'), at(5, 'Sn2', 'solution'),
    at(4, 'G7', 'goal'), at(5, 'Sn3', 'solution'), at(4, 'G11', 'goal'), at(5, 'A2', 'assumption'), at(5, 'Sn5', 'solution', true),
    at(4, 'G12', 'goal'), at(5, 'Sn6', 'solution'),
    at(3, 'G4', 'goal'), at(4, 'Sn7', 'solution'),
  ];
};

test("run 1's findings go to the defect they state: above through the defect's own goal, two words, the nodes named", () => {
  const tree = treeOf(run1());
  // The plants as run 1's plant stage recorded them: no `above`, which came later.
  const on = { D1: ['s1', 'g1'], D2: ['sn4', 'g8'], D3: ['g12', 'sn6'], D4: ['g3'], D5: ['g4', 'sn7'], D6: ['g7', 'sn3'], D7: ['g8', 'sn6'], D8: ['g2', 'a3'], D9: ['g5', 'sn1'], D10: ['g11', 'sn5'] };
  const plants = Object.entries(on).map(([id, countOn]) => ({ id, countOn, identifiers: Object.fromEntries(countOn.map((one) => [one, tree.nodes.get(one).identifier])) }));
  const finding = (id, node, problem) => ({ id, node: { id: node, identifier: node.toUpperCase() }, doubt: 'undermining', problem, repair: '', status: 'open' });
  // Shortened from run 1's, with the words of each defect they used.
  const findings = [
    finding('F1', 'g1', "C1 puts the haul drive out of scope. Under SF-3 (H3, OR-3) a door opens on the haul drive's stopped signal, and H2 is prevented only if the car cannot leave without the permission: G1 assumes this without stating it, and cites no own safety case for the haul drive."),
    finding('F2', 'g1', 'G1 says the system is acceptably safe now, but the hazard log records H4 as OPEN with verification outstanding; its only support, EV-09, is planned for April 2026, with no result yet.'),
    finding('F5', 's1', 'Arguing hazard by hazard shows G1 only if the hazard log is complete, and A1 simply assumes it; a person could be hurt in ways H1 to H4 do not name, such as with no car at the platform.'),
    finding('F7', 'g2', 'Under G8, EV-08 (TR-PDS-008, 2025) tested door PD-A-0001, a prototype, not a production PD-B door; EV-07 covers the Lower Station only.'),
    finding('F9', 'g2', 'G9, which G2 depends on, holds only given the daily door test and weekly FM test, and no procedure at G2 states them.'),
    finding('F27', 'g3', "G3 claims OR-5 is met and relies on G11's rate below 1e-8 per hour, but Sn5 gives 4.1e-8 per hour, higher than G11 claims."),
    finding('F28', 'g3', "G3's claim may be false over the service life: G7 says the lock switches need no replacement, but EV-03 shows an LS-B failure at 171,400 cycles and replacement at 150,000, as assumed for OR-5's rate."),
    finding('F32', 'g3', 'G12 claims the interlock behaved at both stations, but its only evidence, Sn6 (EV-07, a field trial), is from the Lower Station and says nothing of the Upper Station; a trial cannot show a rate of 1e-7 per hour for OR-5.'),
    finding('F33', 'g3', 'EV-02 (Sn1) model-checks the interlock logic, but a model is not the code: nothing shows it conforms to firmware 2.1.0 as implemented, and EV-05 is not linked to it.'),
  ];
  const where = (result) => Object.fromEntries(findings.map((one) => [one.id, result.defects.filter((defect) => defect.findings.includes(one.id)).map((defect) => defect.id).join('+') || '-']));
  // Given the planted case, as the score stage now reads it.
  assert.deepEqual(where(score(key, plants, findings, {}, tree)), { F1: 'D4', F2: 'D5', F5: '-', F7: 'D2', F9: '-', F27: 'D10', F28: 'D6', F32: 'D3', F33: 'D9' });
  // As run 1 was scored, with nothing above: a finding on G3 went to D4, one above a defect to none.
  const before = where(score(key, plants, findings));
  assert.equal(before.F7, '-');
  assert.equal(before.F33, '-');
  // EV-07 is above G3 only through G12, D3's goal, not D7's: D7 is not above G3.
  assert.ok(!aboveOf(on.D7, tree.parents).includes('g3'));
  assert.deepEqual(aboveOf(on.D7, tree.parents).sort(), ['g1', 'g2', 's1']);
  assert.deepEqual(aboveOf(on.D3, tree.parents).sort(), ['g1', 'g3', 's1']);
});

test('after a removal, identifiers are renumbered so no hole gives it away', () => {
  /** A row whose identifier is given, not made from its id. */
  const named = (level, id, kind, identifier) => ({ level, node: { id, identifier, kind }, text: id });
  // D1 took G12 and Sn7 (H3's goal and its evidence) and D4 took A1; D5 added Sn9 and D8 A3.
  const planted = treeOf([
    named(1, 'g1', 'Goal', 'G1'),
    named(2, 's1', 'Strategy', 'S1'),
    named(3, 'g11', 'Goal', 'G11'),
    named(4, 'sn6', 'Solution', 'Sn6'),
    named(3, 'g13', 'Goal', 'G13'),
    named(4, 'sn8', 'Solution', 'Sn8'),
    named(4, 'sn9', 'Solution', 'Sn9'),
    named(4, 'a2', 'Assumption', 'A2'),
    named(4, 'a3', 'Assumption', 'A3'),
    named(3, 'g2', 'Goal', 'G2'),
    named(4, 'sn6', 'Solution', 'Sn6'),
  ]);
  assert.equal(consecutive(planted), false);
  const changes = renumber(planted);
  // Each kind from 1, in the order of the numbers it had; a node at its number keeps it.
  assert.deepEqual(changes, [
    { id: 'g11', from: 'G11', to: 'G3' },
    { id: 'g13', from: 'G13', to: 'G4' },
    { id: 'sn6', from: 'Sn6', to: 'Sn1' },
    { id: 'sn8', from: 'Sn8', to: 'Sn2' },
    { id: 'sn9', from: 'Sn9', to: 'Sn3' },
    { id: 'a2', from: 'A2', to: 'A1' },
    { id: 'a3', from: 'A3', to: 'A2' },
  ]);
  // Applied in that order, no identifier is ever held by two nodes at once.
  const held = new Map([...planted.nodes.values()].map((node) => [node.identifier, node.id]));
  for (const change of changes) {
    assert.ok(!held.has(change.to) || held.get(change.to) === change.id, `${change.to} is still ${held.get(change.to)}'s`);
    held.delete(change.from);
    held.set(change.to, change.id);
  }
  const after = treeOf([...planted.nodes.values()].map((node) => named(node.level, node.id, node.kind, changes.find((one) => one.id === node.id)?.to ?? node.identifier)));
  assert.equal(consecutive(after), true);
  // Two nodes of one identifier are not consecutive either.
  assert.equal(consecutive(treeOf([named(1, 'x', 'Goal', 'G1'), named(2, 'y', 'Goal', 'G1')])), false);
});
