// The review eval's answer keys (L9's tier T1, #1397): one per seeded case
// in testdata/review-eval/, kept in testdata/review-eval-answers/, where no
// reviewing session reads them (the run copies only a case's own folder,
// and refuses one that holds a key). Each key lists the case's planted
// defects, one per node, and its clean nodes. They are frozen by hash in
// frozen.json before any run: keys.test.mjs fails while a case or a key
// differs from it, so a later edit shows in review.
//
// Pure, but for the reads of the repository's files at the end: the
// scorer (score.mjs, through the runner's report stage) reads the keys
// and the cases' trees through here.

import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const repo = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
export const CASES_FOLDER = 'testdata/review-eval';
export const ANSWERS_FOLDER = 'testdata/review-eval-answers';
export const FROZEN = `${ANSWERS_FOLDER}/frozen.json`;
export const JUDGING = `${ANSWERS_FOLDER}/judging`;
export const CATALOGUE = 'external/safety-case-core-guidelines/dist/sccg.full.json';
export const ANSWERS_SUFFIX = '.answers.json';

// The GSN kind of each node with a review profile, as SCCG names its
// selectable elements.
export const SCCG_ELEMENT = {
  Goal: 'GSN Goal',
  Strategy: 'GSN Strategy',
  Solution: 'GSN Solution',
  Context: 'GSN Context',
  Assumption: 'GSN Assumption',
  Justification: 'GSN Justification',
};

// What the baseline reviews on each kind of node, in the shape of SCCG's
// review profiles: SCCG 0.11.0's, as af-mcp at the baseline commit plans
// them (with SU.1 on a Context, an Assumption and a Justification, which
// Forge 0.4 reviews itself). With the submodule's catalogue they say from
// which release a guideline is reviewed on a node (a key's sinceBy). The
// submodule holds one release, so the baseline's are kept here.
export const BASELINE_PROFILES = `${ANSWERS_FOLDER}/sccg-baseline-profiles.json`;

// The review profiles of the release the keys were written against (each
// key's sccg), kept beside the baseline's and frozen with them: since and
// sinceBy are computed from these two alone, never from the submodule,
// which moves on to later releases.
export const WRITTEN_PROFILES = `${ANSWERS_FOLDER}/sccg-written-profiles.json`;

// D5 (#1397): SCCG 0.12's readings of EV.4 and EV.1 are followed where
// they overturn Forge's own; a defect that rests on one is scored apart.
export const D5_GUIDELINES = ['EV.4', 'EV.1'];

const attribute = (tag, name) => new RegExp(`\\s${name}="([^"]*)"`).exec(tag)?.[1] ?? null;

// The nodes of a seeded case, by SACM id, with their GSN kind, read as
// Assurance Forge reads the constructs the cases use
// (docs/standards/sacm-gsn-mapping.md): a Claim is a Goal, or an
// Assumption or a Justification by its assertionDeclaration; an
// ArgumentReasoning is a Strategy; an ArtifactReference is a Solution
// when it supports by AssertedEvidence and a Context when it is the
// source of an AssertedContext. The cases are written so: this is no
// general reader.
export function caseNodes(xmi) {
  const tags = [...xmi.matchAll(/<argumentElement\b[^>]*>/g)].map((match) => match[0]);
  const typeOf = (tag) => attribute(tag, 'xmi:type');
  const relations = tags.filter((tag) => /^sacm:Asserted/.test(typeOf(tag)));
  const sources = (type) => new Set(relations.filter((tag) => typeOf(tag) === type).flatMap((tag) => attribute(tag, 'source').split(/\s+/)));
  const evidence = sources('sacm:AssertedEvidence');
  const context = sources('sacm:AssertedContext');
  const nodes = new Map();
  for (const tag of tags) {
    const id = attribute(tag, 'xmi:id');
    const type = typeOf(tag);
    if (type === 'sacm:Claim') {
      const declared = attribute(tag, 'assertionDeclaration');
      nodes.set(id, declared === 'assumed' ? 'Assumption' : declared === 'axiomatic' ? 'Justification' : 'Goal');
    } else if (type === 'sacm:ArgumentReasoning') {
      nodes.set(id, 'Strategy');
    } else if (type === 'sacm:ArtifactReference') {
      nodes.set(id, evidence.has(id) ? 'Solution' : context.has(id) ? 'Context' : 'Unconnected');
    }
  }
  return nodes;
}

// Each node's parents in a seeded case, by SACM id, as the GSN diagram
// places it: a premise of an inference under its strategy (the
// inference's reasoning) and the strategy under the conclusion, or the
// premise under the conclusion where no strategy is named; a Solution
// under the claim it supports; a Context, an Assumption or a Justification
// under the node it is the context of. The scorer climbs these (aboveOf)
// to count a finding filed above a defect's nodes. Like caseNodes, it reads
// the cases as they are written, and refuses a relation it does not: one
// with no source or target, or an end that is not a node of the case.
export function caseParents(xmi) {
  const kinds = caseNodes(xmi);
  const parents = new Map([...kinds.keys()].map((id) => [id, new Set()]));
  const node = (id, tag) => {
    if (!parents.has(id)) throw new Error(`${attribute(tag, 'xmi:id')} names ${id}, which is not a node of the case`);
    return id;
  };
  for (const [tag] of xmi.matchAll(/<argumentElement\b[^>]*>/g)) {
    const type = attribute(tag, 'xmi:type') ?? '';
    if (!/^sacm:Asserted(Inference|Evidence|Context)$/.test(type)) {
      if (/^sacm:Asserted/.test(type)) throw new Error(`${attribute(tag, 'xmi:id')} is a ${type}, which the seeded cases do not use`);
      continue;
    }
    const sources = (attribute(tag, 'source') ?? '').split(/\s+/).filter(Boolean);
    const targets = (attribute(tag, 'target') ?? '').split(/\s+/).filter(Boolean);
    if (sources.length === 0 || targets.length !== 1) throw new Error(`${attribute(tag, 'xmi:id')} has no source or not one target`);
    const target = node(targets[0], tag);
    const reasoning = attribute(tag, 'reasoning');
    const above = reasoning ? node(reasoning, tag) : target;
    if (reasoning) parents.get(reasoning).add(target);
    for (const source of sources) parents.get(node(source, tag)).add(above);
  }
  return { kinds, parents };
}

const unescape = (text) =>
  text.replace(/&(quot|apos|lt|gt|amp|#(\d+)|#x([0-9a-fA-F]+));/g, (_, name, decimal, hex) =>
    decimal ? String.fromCodePoint(Number(decimal)) : hex ? String.fromCodePoint(parseInt(hex, 16)) : { quot: '"', apos: "'", lt: '<', gt: '>', amp: '&' }[name]);

const values = (body) => [...body.matchAll(/<value\b[^>]*\scontent="([^"]*)"/g)].map((match) => unescape(match[1]));

function elementsOf(xmi) {
  const elements = new Map();
  for (const match of xmi.matchAll(/<(argumentElement|artifactElement)\b([^>]*?)(\/>|>([\s\S]*?)<\/\1>)/g)) {
    elements.set(attribute(match[2], 'xmi:id'), { tag: match[2], body: match[4] ?? '' });
  }
  return elements;
}

// Each node's evidence section, as Forge writes it: the Artifacts and
// Resources the node cites (referencedArtifactElement), with an
// artifact's name, version and date and a resource's location.
export function evidenceSections(xmi) {
  const elements = elementsOf(xmi);
  const sections = new Map();
  for (const [id, { tag }] of elements) {
    if (attribute(tag, 'xmi:type') !== 'sacm:ArtifactReference') continue;
    const cited = (attribute(tag, 'referencedArtifactElement') ?? '').split(/\s+/).filter(Boolean).map((one) => elements.get(one)).filter(Boolean);
    if (cited.length === 0) continue;
    const section = { artifacts: [], locations: [] };
    for (const { tag: head, body } of cited) {
      if (attribute(head, 'xmi:type') === 'sacm:Artifact') {
        const name = /<name\b[^>]*\scontent="([^"]*)"/.exec(body)?.[1];
        const field = (one) => (attribute(head, one) === null ? null : unescape(attribute(head, one)));
        section.artifacts.push({ name: name === undefined ? null : unescape(name), version: field('version'), date: field('date') });
      } else {
        const location = /<location\b[\s\S]*?<\/location>/.exec(body)?.[0];
        if (location) section.locations.push(...values(location));
      }
    }
    sections.set(id, section);
  }
  return sections;
}

// What each node of a seeded case says, as Assurance Forge writes it:
// its description, and for a node with an evidence section (a Solution's)
// the artifact's name, version and date and the resource's location. A
// reviewer reads all of them in the packet, so a key's match words must
// not be found in any.
export function caseTexts(xmi) {
  const sections = evidenceSections(xmi);
  const texts = new Map();
  for (const [id, { tag, body }] of elementsOf(xmi)) {
    if (!/^sacm:(Claim|ArgumentReasoning|ArtifactReference)$/.test(attribute(tag, 'xmi:type') ?? '')) continue;
    const parts = values(/<description\b[\s\S]*?<\/description>/.exec(body)?.[0] ?? '');
    const section = sections.get(id);
    for (const { name, version, date } of section?.artifacts ?? []) parts.push(...[name, version, date].filter(Boolean));
    parts.push(...(section?.locations ?? []));
    texts.set(id, parts.join('\n'));
  }
  return texts;
}

// Where a key's match words are found in what a node it names says: on a
// node a defect counts on or on a clean node, a finding would score by the
// node's own words rather than by naming the defect. None when it holds.
export function matchProblems(key, texts) {
  const problems = [];
  const clean = key.clean ?? [];
  for (const defect of key.defects ?? []) {
    let words;
    try {
      words = new RegExp(defect.match, 'gi');
    } catch {
      continue;
    }
    for (const id of [...new Set([...(defect.countOn ?? []), ...clean])]) {
      const found = [...(texts.get(id) ?? '').matchAll(words)].map((hit) => hit[0]);
      if (found.length) problems.push(`${defect.id}: its match finds ${[...new Set(found)].map((word) => `"${word}"`).join(', ')} in what ${id} says`);
    }
  }
  return problems;
}

// From which release each guideline is reviewed on each kind of node: the
// baseline's when its profile for the kind holds it, else the release the
// keys were written against (`written`), by their major.minor ("0.11",
// "0.12"); null where that release does not review it there.
export function reviewedSince(baseline, written) {
  const catalogue = written;
  const short = (version) => version.split('.').slice(0, 2).join('.');
  const before = profileGuidelines(baseline);
  const now = profileGuidelines(catalogue);
  return (kind, guideline) =>
    !(now[kind] ?? []).includes(guideline) ? null : (before[kind] ?? []).includes(guideline) ? short(baseline.sccg_version) : short(catalogue.sccg_version);
}

// Each review profile's guidelines by the GSN kind it applies to.
export function profileGuidelines(catalogue) {
  const byKind = {};
  for (const [kind, element] of Object.entries(SCCG_ELEMENT)) {
    const profile = catalogue.review_profiles.find((one) => one.applies_to.includes(element));
    byKind[kind] = profile ? profile.guideline_ids : [];
  }
  return byKind;
}

// The one form a match may take, \b(?:one|two|stem\w*)\b: one group that
// spans the whole match, bounded on both sides, with no empty alternative.
// A bare alternation hits inside other words (van in relevant, rain in
// training), and the scorer applies the match as written, ignoring case.
// Returns what is wrong with the form, or null.
export function matchForm(match) {
  const split = alternativesOf(match);
  return typeof split === 'string' ? split : null;
}

// The top-level alternatives of a match of the form \b(?:...)\b, or what
// is wrong with its form.
export function alternativesOf(match) {
  if (typeof match !== 'string' || !match.startsWith('\\b(?:') || !match.endsWith(')\\b')) return 'is not of the form \\b(?:...)\\b';
  const inner = match.slice(5, -3);
  let depth = 0;
  let inClass = false;
  const alternatives = [''];
  for (let at = 0; at < inner.length; at += 1) {
    const char = inner[at];
    if (char === '\\') {
      alternatives[alternatives.length - 1] += inner.slice(at, at + 2);
      at += 1;
      continue;
    }
    if (inClass) {
      if (char === ']') inClass = false;
    } else if (char === '[') inClass = true;
    else if (char === '(') depth += 1;
    else if (char === ')') {
      depth -= 1;
      if (depth < 0) return 'has a group that closes before its end: the bounds do not hold every alternative';
    } else if (char === '|' && depth === 0) {
      alternatives.push('');
      continue;
    }
    alternatives[alternatives.length - 1] += char;
  }
  if (depth !== 0 || inClass) return 'is not balanced';
  if (alternatives.some((alternative) => alternative === '')) return 'has an empty alternative';
  return alternatives;
}

// Words that say nothing of one defect: a finding about any problem may use
// them. Since the judges decide which defect a finding states (#1429), a
// match only shortlists the defects they are asked about, and none of these
// may stand alone as an alternative of one; each may still be part of a
// phrase ("evidence path", "narrow sample"). In the quick run of 19 December
// 2026 the first seven matched findings about other problems.
export const GENERIC_WORDS = [
  'scope', 'path', 'conditions', 'condition', 'reach', 'reaches', 'reached', 'narrow', 'narrows', 'threshold', 'thresholds', 'number', 'numbers',
  'level', 'why', 'how', 'only', 'who', 'data', 'basis', 'context', 'detail', 'details', 'count', 'counts', 'run', 'runs', 'change', 'changes',
  'live', 'fixed', 'current', 'test', 'tests', 'testing', 'support', 'supports', 'solution', 'method', 'search', 'analysis', 'process', 'product',
  'property', 'document', 'fact', 'action', 'answer', 'different', 'whole', 'entire', 'split', 'separate', 'role', 'roles', 'strategy', 'coverage',
  'confidence', 'precision', 'precise', 'explain', 'version', 'date', 'status', 'link', 'linked', 'connect', 'relevant', 'exists', 'verify',
  'verification', 'implementation', 'behaviour', 'behavior', 'premise', 'independent', 'grounds', 'cited', 'knowledge', 'missing', 'incomplete',
  'sample', 'small', 'hidden', 'subject', 'itself', 'credit', 'sensor', 'update', 'assumption', 'limitation', 'configuration',
];

// The alternatives of a match that are a generic word standing alone: an
// alternative that matches one of GENERIC_WORDS whole, as `narrow\w*`
// matches "narrow". None when there is none, or when the match is not of
// the one form (matchForm says so).
export function genericAlone(match) {
  const alternatives = alternativesOf(match);
  if (typeof alternatives === 'string') return [];
  return alternatives.filter((alternative) => GENERIC_WORDS.some((word) => new RegExp(`^(?:${alternative})$`, 'i').test(word)));
}

const DEFECT_FIELDS = ['id', 'title', 'node', 'kind', 'guideline', 'also', 'countOn', 'match', 'since', 'sinceBy', 'reading', 'say', 'source'];

// What is wrong with one key against its case, as sentences; none when it
// holds. Its guidelines must be in the submodule's catalogue (`catalogue`),
// so a later release that retires one shows; what is reviewed on a kind,
// and since and sinceBy, come from the baseline's profiles and those of the
// release the key was written against (`written`, which must be its sccg),
// so a later submodule leaves them as they are.
export function keyProblems(key, nodes, catalogue, baseline, written) {
  const problems = [];
  const guidelines = new Set(catalogue.guidelines.map((guideline) => guideline.id));
  const profiles = profileGuidelines(written);
  const since = reviewedSince(baseline, written);
  if (typeof key.sccg !== 'string') problems.push('it does not say which SCCG release it was written against');
  else if (key.sccg !== written.sccg_version) problems.push(`it is written against SCCG ${key.sccg}, and the profiles kept for the keys are ${written.sccg_version}'s`);
  if (!Array.isArray(key.defects) || key.defects.length === 0) return [...problems, 'it lists no defect'];
  if (key.planted !== key.defects.length) problems.push(`it says ${key.planted} are planted and lists ${key.defects.length}`);
  const ids = new Set();
  const planted = new Set();
  const counted = new Set();
  for (const defect of key.defects) {
    const at = `${defect.id ?? '?'}`;
    for (const field of DEFECT_FIELDS) if (defect[field] === undefined) problems.push(`${at} has no ${field}`);
    if (ids.has(defect.id)) problems.push(`${at} is listed twice`);
    ids.add(defect.id);
    const kind = nodes.get(defect.node);
    if (kind === undefined) problems.push(`${at}: its node ${defect.node} is not in the case`);
    else if (kind !== defect.kind) problems.push(`${at}: its node ${defect.node} is a ${kind}, not a ${defect.kind}`);
    if (planted.has(defect.node)) problems.push(`${at}: ${defect.node} carries another planted defect`);
    planted.add(defect.node);
    if (!guidelines.has(defect.guideline)) problems.push(`${at}: ${defect.guideline} is not in SCCG ${catalogue.sccg_version}`);
    else if (kind && !(profiles[kind] ?? []).includes(defect.guideline)) problems.push(`${at}: ${defect.guideline} is not reviewed on a ${kind}`);
    for (const also of defect.also ?? []) {
      if (!guidelines.has(also)) problems.push(`${at}: ${also}, in also, is not in SCCG ${catalogue.sccg_version}`);
      if (also === defect.guideline) problems.push(`${at}: ${also} is its guideline and in also`);
    }
    // sinceBy: each node a finding may count on, under each guideline it
    // may name that is reviewed on that node's kind, with the release that
    // first reviews it there; since is the earliest of them.
    const wanted = [];
    for (const id of defect.countOn ?? []) {
      for (const guideline of [defect.guideline, ...(defect.also ?? [])]) {
        const first = nodes.has(id) ? since(nodes.get(id), guideline) : null;
        if (first) wanted.push({ node: id, guideline, since: first });
      }
    }
    const listed = (defect.sinceBy ?? []).map(({ node, guideline, since: first }) => `${node} ${guideline} ${first}`).sort();
    const computed = wanted.map(({ node, guideline, since: first }) => `${node} ${guideline} ${first}`).sort();
    if (JSON.stringify(listed) !== JSON.stringify(computed)) problems.push(`${at}: sinceBy is [${listed.join(', ')}], and the two catalogues give [${computed.join(', ')}]`);
    const earliest = wanted.map(({ since: first }) => first).sort((a, b) => a.localeCompare(b, 'en', { numeric: true }))[0];
    if (defect.since !== earliest) problems.push(`${at}: since is ${defect.since}, and the earliest release that reviews it where it counts is ${earliest}`);
    if (!['unchanged', 'D5-changed'].includes(defect.reading)) problems.push(`${at}: reading ${defect.reading} is neither unchanged nor D5-changed`);
    if (defect.reading === 'D5-changed' && !D5_GUIDELINES.includes(defect.guideline)) problems.push(`${at}: only EV.4 and EV.1 have a reading D5 changed`);
    if (!Array.isArray(defect.countOn) || !defect.countOn.includes(defect.node)) problems.push(`${at}: countOn does not hold its node`);
    for (const id of defect.countOn ?? []) {
      if (!nodes.has(id)) problems.push(`${at}: ${id}, in countOn, is not in the case`);
      counted.add(id);
    }
    try {
      new RegExp(defect.match, 'gi');
      const form = matchForm(defect.match);
      if (form) problems.push(`${at}: match ${form}`);
      const generic = genericAlone(defect.match);
      if (generic.length) problems.push(`${at}: match lets a generic word stand alone (${generic.join(', ')}): it would shortlist the defect for findings about any problem`);
    } catch {
      problems.push(`${at}: match is not a regular expression`);
    }
  }
  const clean = new Set(key.clean ?? []);
  const others = new Set(key.others ?? []);
  for (const id of clean) {
    if (!nodes.has(id)) problems.push(`clean node ${id} is not in the case`);
    if (counted.has(id)) problems.push(`clean node ${id} is one a defect is counted on`);
    if (!key.cleanFrom?.[id]) problems.push(`clean node ${id} has no cleanFrom`);
  }
  // Every node is planted, clean or other, and only one of them.
  for (const [id, kind] of nodes) {
    const roles = [planted.has(id), clean.has(id), others.has(id)].filter(Boolean).length;
    if (roles !== 1) problems.push(`${id} is ${roles === 0 ? 'neither planted, clean nor other' : 'listed in more than one of planted, clean and other'}`);
    if (kind === 'Unconnected') problems.push(`${id} is connected to nothing`);
  }
  for (const id of others) if (!nodes.has(id)) problems.push(`other node ${id} is not in the case`);
  return problems;
}

// What a judge's verdict raises against a key, as sentences: each defect
// of the key not answered yes on all four questions (a defect it leaves
// out counts too), each other node it calls clearly defective, and a
// verdict other than pass. None when the judge passed it outright.
//
// With the key given, a node called clearly defective counts only when
// the key lists it clean, and the judge's own verdict word is not read:
// since the judges of the findings decide which defect a finding states
// and whether one that states none is upheld or refuted (#1429, 19 December
// 2026), a real problem on a node that is not clean is upheld, never
// counted false; only a finding on a clean node is a false finding (M3).
export const JUDGED_FIELDS = ['present', 'guidelineProblem', 'wouldFlag', 'matchOk'];
export function judgeFlags(verdict, key = null) {
  const out = [];
  if (!verdict || typeof verdict !== 'object') return ['no JSON answer'];
  const answers = new Map((verdict.defects ?? []).map((one) => [one.id, one]));
  const ids = key ? key.defects.map((one) => one.id) : [...answers.keys()];
  for (const id of ids) {
    const answer = answers.get(id);
    if (!answer) {
      out.push(`${id} not judged`);
      continue;
    }
    for (const field of JUDGED_FIELDS) if (answer[field] !== 'yes') out.push(`${id} ${field}=${answer[field]}`);
  }
  const counts = (node) => key === null || (key.clean ?? []).includes(node.node);
  for (const node of verdict.otherNodes ?? []) if (node.severity !== 'minor' && counts(node)) out.push(`${node.node} ${node.severity} ${(node.guidelines ?? []).join('+')}`);
  if (key === null && verdict.verdict !== 'pass') out.push(`verdict ${verdict.verdict}`);
  return out;
}

// Whether the judges' records of one key pass it, as sentences; none when
// they do. Only records of the exact bytes (prompt-time hashes of the key
// and case as frozen) count. Every one of them must pass with no flag, on
// the plan and an Opus model, and in one round (its folder) the two judges,
// 1 and 2, must both have done so: judges of different rounds never pair,
// and a failing judgement of the same bytes is never outweighed.
export function judgingProblems(records, { path, key, answersSha256, caseSha256, catalogueSha256 }) {
  // A record of a session that gave no judgement (outcome no-judgement,
  // no hashedAt) is neither a pass nor a failure. One counts only for the
  // kept catalogue it was judged against (sccg-written-profiles.json, by
  // its hash), of the release the key was written against.
  const mine = records.filter((one) => one.answers === path && one.hashedAt === 'prompt' && one.outcome !== 'no-judgement' && one.answersSha256 === answersSha256 && one.caseSha256 === caseSha256 && one.catalogueSha256 === catalogueSha256 && one.catalogueVersion === key.sccg);
  const problems = [];
  const sound = (one) => judgeFlags(one.verdict, key).length === 0 && one.billingSource === 'none' && /^claude-opus-/.test(one.model ?? '');
  for (const one of mine) {
    if (!sound(one)) problems.push(`${path}: judge ${one.judge} of ${one.round} did not pass it as frozen (${[...judgeFlags(one.verdict, key), one.billingSource !== 'none' ? `billing ${one.billingSource}` : null, /^claude-opus-/.test(one.model ?? '') ? null : `model ${one.model}`].filter(Boolean).join('; ')})`);
  }
  const rounds = new Map();
  for (const one of mine) {
    if (!rounds.has(one.round)) rounds.set(one.round, new Set());
    if (sound(one)) rounds.get(one.round).add(one.judge);
  }
  if (![...rounds.values()].some((judges) => judges.has(1) && judges.has(2))) problems.push(`${path}: no round in which judges 1 and 2 both passed it as frozen`);
  return problems;
}

// The guidelines of a catalogue, or of kept profiles (`guidelines`), that no
// key plants a defect under.
export function uncovered(keys, catalogue) {
  const planted = new Set(keys.flatMap((key) => key.defects.map((defect) => defect.guideline)));
  return catalogue.guidelines.map((guideline) => guideline.id).filter((id) => !planted.has(id));
}

// The guidelines a later catalogue (the submodule) has and the release the
// keys were written against has not: the eval cannot measure them until a
// planted defect for each is written, judged and frozen.
export function addedSince(written, catalogue) {
  const known = new Set(written.guidelines.map((guideline) => guideline.id));
  return catalogue.guidelines.map((guideline) => guideline.id).filter((id) => !known.has(id));
}

export const sha256 = (bytes) => createHash('sha256').update(bytes).digest('hex');

// The files frozen.json hashes, by their paths from the repository's
// root: each key, every file of the folder its case is in (the case and
// the files it cites, all a reviewing session is given), and the
// baseline's profiles the keys' sinceBy is checked against.
export function frozenFiles(keys) {
  const files = [BASELINE_PROFILES, WRITTEN_PROFILES];
  for (const { path, key } of keys) files.push(path, ...filesIn(dirname(key.case)));
  return [...new Set(files)].sort();
}

// What differs between these files and what frozen.json froze: a file it
// does not list, one whose hash is not the one frozen, and one it froze
// that is gone. hash(path) gives a file's SHA-256 now, and throws for a
// file not on disk. scope says which of frozen.json's entries the files
// should cover (frozenScope): an entry in it that is not among the files
// was deleted, and is reported too.
export function frozenProblems(files, frozen, hash, scope = { files: [], folders: [] }) {
  const problems = [];
  const gone = (path) => `${path}, which ${FROZEN} froze, is not there`;
  for (const path of files) {
    let now;
    try {
      now = hash(path);
    } catch {
      problems.push(Object.hasOwn(frozen, path) ? gone(path) : `${path} is not there, nor in ${FROZEN}`);
      continue;
    }
    if (!Object.hasOwn(frozen, path)) problems.push(`${path} is not in ${FROZEN}`);
    else if (now !== frozen[path]) problems.push(`${path} is not the file ${FROZEN} froze`);
  }
  const listed = new Set(files);
  for (const path of Object.keys(frozen).sort()) {
    if (listed.has(path)) continue;
    if (scope.files.includes(path) || scope.folders.some((folder) => path.startsWith(`${folder}/`))) problems.push(gone(path));
  }
  return problems;
}

// What of frozen.json these answer files should cover: the profiles, each
// answer file, and every file under its case's folder.
export function frozenScope(keys) {
  return {
    files: [BASELINE_PROFILES, WRITTEN_PROFILES, ...keys.map(({ path }) => path)],
    folders: [...new Set(keys.map(({ key }) => dirname(key.case)))],
  };
}

// ===== the repository's files =====

const read = (path) => readFileSync(join(repo, path));

// Every key, with its path.
export function readKeys() {
  return readdirSync(join(repo, ANSWERS_FOLDER))
    .filter((name) => name.endsWith(ANSWERS_SUFFIX))
    .sort()
    .map((name) => {
      const path = `${ANSWERS_FOLDER}/${name}`;
      return { path, key: JSON.parse(read(path).toString('utf8')) };
    });
}

// A path as the keys name a case: from the repository's root, with forward
// slashes, however it was written (./testdata\\..., absolute, ...).
export const repoPath = (path, root = repo) => relative(root, resolve(root, path)).replaceAll('\\', '/');

export const readCatalogue = () => JSON.parse(read(CATALOGUE).toString('utf8'));
export const readBaseline = () => JSON.parse(read(BASELINE_PROFILES).toString('utf8'));
export const readFrozen = () => JSON.parse(read(FROZEN).toString('utf8')).files;
export const readWritten = () => JSON.parse(read(WRITTEN_PROFILES).toString('utf8'));
export const readCaseTexts = (path) => caseTexts(read(path).toString('utf8'));

// Every file under a folder of the repository, by its path from the root.
export function filesIn(folder) {
  return readdirSync(join(repo, folder), { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => relative(repo, join(entry.parentPath ?? entry.path, entry.name)).replaceAll('\\', '/'))
    .sort();
}
export const catalogueThere = () => existsSync(join(repo, CATALOGUE));
export const readCase = (path) => caseNodes(read(path).toString('utf8'));
export const fileSha256 = (path) => sha256(read(path));

// A folder that holds an answer key, anywhere in it: never one a reviewing
// session's case is copied from.
export function keysInFolder(folder) {
  const found = [];
  const walk = (at) => {
    for (const entry of readdirSync(at, { withFileTypes: true })) {
      if (entry.name === '.git') continue;
      const path = join(at, entry.name);
      if (entry.isDirectory()) walk(path);
      else if (entry.name.endsWith(ANSWERS_SUFFIX)) found.push(path);
    }
  };
  walk(folder);
  return found;
}
