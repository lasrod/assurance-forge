// The challenge trial's planting and scoring (CR13, G6 of
// docs/roadmap/challenge-round.md), with no I/O: ui/scripts/challenge-trial.mjs
// reads the case and the review through af-mcp and hands them here.
//
// The answer key is testdata/authoring/challenge-trial/planted-defects.json.
// Each defect finds its nodes in the built case by kind, words and place
// (`locate`), since a model built the case and its identifiers are not known
// before; is planted by the commands `propose` takes (`commands`), filled in
// with the ids found; and is counted found when a finding states it: one on
// its nodes (`countOn`) or on a node above them (`aboveOf`) with two of its
// words (`match`). A finding goes to the defect whose words it uses most,
// then whose nodes it names, so one about another defect's figures is not
// counted for a defect only because it sits on that defect's node. One word
// is not enough even on the node: in run 1 a single shared word ("person",
// "procedure", "no car") put findings about other things under D1 and D8.
// The words are a first sort, not a judgement: the maintainer confirms each
// count and judges every other finding (`judged`), the judges' brief
// (challenge-judging.mjs) says how.

/** The kinds of doubt CR4 names. */
export const DOUBTS = ['rebutting', 'undercutting', 'undermining'];

/**
 * The tree as rows from `argument_tree`, each with the parent it is placed
 * under: the nearest row above it one level up. A node under two parents
 * appears twice (`reference` on the second), so it has both.
 */
export function treeOf(rows) {
  const nodes = new Map();
  const parents = new Map();
  const stack = [];
  rows.forEach((row, order) => {
    const node = row.node;
    stack[row.level] = node.id;
    stack.length = row.level + 1;
    const parent = row.level > 1 ? stack[row.level - 1] : undefined;
    if (!nodes.has(node.id)) {
      nodes.set(node.id, {
        id: node.id,
        identifier: node.identifier ?? '',
        kind: node.kind ?? '',
        text: [row.text, row.statement].filter(Boolean).join(' '),
        level: row.level,
        order,
      });
      parents.set(node.id, new Set());
    }
    if (parent) parents.get(node.id).add(parent);
  });
  return { nodes, parents };
}

const sameKind = (wanted, kind) => wanted === '*' || wanted.toLowerCase() === String(kind).toLowerCase();

/**
 * The nodes a defect's `locate` names, in the order given: each by its kind,
 * its words (identifier and text) and, with `above`, among the parents of a
 * node named before it. Several matching: those with `prefer`'s words, then
 * the highest in the tree, then the first. `missing` lists the names not
 * found that are not optional.
 */
export function locate(tree, locators) {
  const found = {};
  const missing = [];
  for (const [name, wanted] of Object.entries(locators)) {
    let candidates = [...tree.nodes.values()];
    if (wanted.above) {
      const below = found[wanted.above];
      const above = below ? tree.parents.get(below) ?? new Set() : new Set();
      candidates = candidates.filter((node) => above.has(node.id));
    }
    candidates = candidates.filter((node) => sameKind(wanted.kind, node.kind));
    if (wanted.text) {
      const words = new RegExp(wanted.text, 'i');
      candidates = candidates.filter((node) => words.test(`${node.identifier} ${node.text}`));
    }
    if (wanted.prefer) {
      const words = new RegExp(wanted.prefer, 'i');
      const preferred = candidates.filter((node) => words.test(`${node.identifier} ${node.text}`));
      if (preferred.length > 0) candidates = preferred;
    }
    candidates.sort((a, b) => a.level - b.level || a.order - b.order);
    if (candidates[0]) found[name] = candidates[0].id;
    else if (!wanted.optional) missing.push(name);
  }
  return { found, missing };
}

/** The names a defect's commands fill in: `{name}`, `{resource:name}`, `{artifact:name}`. */
export function namesIn(commands) {
  const names = new Set();
  for (const command of commands) {
    for (const value of Object.values(command)) {
      const match = typeof value === 'string' ? /^\{(?:resource:|artifact:)?([a-z0-9]+)\}$/i.exec(value) : null;
      if (match) names.add(match[1]);
    }
  }
  return [...names];
}

/**
 * The commands with the ids found: `{name}` the node's SACM id,
 * `{resource:name}` and `{artifact:name}` the first resource and artifact
 * the Solution cites (null when none, which makes one). `$name` is a local
 * name of the proposal, left as it is.
 */
export function fill(commands, found, cites = {}) {
  return commands.map((command) =>
    Object.fromEntries(
      Object.entries(command).map(([field, value]) => {
        if (typeof value !== 'string') return [field, value];
        const match = /^\{(resource:|artifact:)?([a-z0-9]+)\}$/i.exec(value);
        if (!match) return [field, value];
        const [, what, name] = match;
        if (!what) {
          if (!found[name]) throw new Error(`no node for ${name}`);
          return [field, found[name]];
        }
        const cited = cites[name] ?? {};
        return [field, (what === 'resource:' ? cited.resource : cited.artifact) ?? null];
      }),
    ),
  );
}

/** The nodes a defect's commands change, by id: what two plants must not share. */
function touched(defect, found) {
  return namesIn(defect.commands)
    .map((name) => found[name])
    .filter(Boolean);
}

/**
 * Which defects to plant in the case `tree`: D1 to D10 where each finds its
 * nodes, and for each that does not, a spare that finds its own and changes
 * no node another plant changes. Removals go last, so that what they take
 * with them is not named by another. Each plant: the defect, the ids found,
 * and why any was left out.
 */
export function choosePlants(key, tree) {
  const chosen = [];
  const left = [];
  const used = new Set();
  const tryOne = (defect) => {
    const { found, missing } = locate(tree, defect.locate);
    if (missing.length > 0) {
      left.push({ id: defect.id, why: `not found in the case: ${missing.join(', ')}` });
      return false;
    }
    const ids = touched(defect, found);
    const clash = ids.find((id) => used.has(id));
    if (clash && defect.spare) {
      left.push({ id: defect.id, why: `changes ${tree.nodes.get(clash)?.identifier ?? clash}, which another plant changes` });
      return false;
    }
    for (const id of ids) used.add(id);
    chosen.push({ defect, found });
    return true;
  };
  for (const defect of key.defects.filter((one) => !one.spare)) tryOne(defect);
  for (const defect of key.defects.filter((one) => one.spare)) {
    if (chosen.length >= key.planted) break;
    tryOne(defect);
  }
  chosen.sort((a, b) => Number(Boolean(a.defect.removes)) - Number(Boolean(b.defect.removes)));
  return { chosen, left };
}

/**
 * The identifiers to change so that each kind's numbers run 1, 2, 3, …
 * with no hole: a removal (D1, D4) leaves one that gives it away. By
 * prefix (G, S, Sn, C, A, J), in the order of the numbers they have, each
 * takes the next number; a node keeps its identifier where it already has
 * it. Taken in that order, a new identifier is never one another node still
 * holds. Identifiers not of a prefix and a number are left as they are.
 */
export function renumber(tree) {
  const byPrefix = new Map();
  for (const node of tree.nodes.values()) {
    const match = /^([A-Za-z]+)(\d+)$/.exec(node.identifier);
    if (!match) continue;
    const [, prefix, number] = match;
    if (!byPrefix.has(prefix)) byPrefix.set(prefix, []);
    byPrefix.get(prefix).push({ id: node.id, from: node.identifier, number: Number(number) });
  }
  const changes = [];
  for (const [prefix, nodes] of byPrefix) {
    nodes.sort((a, b) => a.number - b.number);
    nodes.forEach((node, index) => {
      const to = `${prefix}${index + 1}`;
      if (to !== node.from) changes.push({ id: node.id, from: node.from, to });
    });
  }
  return changes;
}

/** Whether each kind's identifiers run 1 to n with no hole and no repeat. */
export function consecutive(tree) {
  return renumber(tree).length === 0;
}

/**
 * The nodes above a plant's nodes `ids`, by `parents`. A node of the plant
 * whose parent is also one of its nodes is climbed only through that parent:
 * a Solution under two goals is above the defect only through the goal the
 * defect is about (EV-07 under G8 for D7, under G12 for D3), so the other
 * goal and what is above it are not.
 */
export function aboveOf(ids, parents) {
  const above = new Set();
  const climb = (id) => {
    const all = [...(parents.get(id) ?? [])];
    const own = all.filter((parent) => ids.includes(parent));
    return own.length > 0 ? own : all;
  };
  const next = [...ids];
  while (next.length > 0) {
    for (const parent of climb(next.pop())) {
      if (above.has(parent) || ids.includes(parent)) continue;
      above.add(parent);
      next.push(parent);
    }
  }
  return [...above];
}

/**
 * The plants as recorded once made: each defect's id, the ids of the nodes
 * a finding about it may be on (`countOn`, `$name` from what the proposal
 * named), the nodes above those in the planted case (`above`, from
 * `parents`, `aboveOf`), and those nodes' identifiers after planting.
 */
export function recordPlant(defect, found, named = {}, identifiers = {}, parents = new Map()) {
  const ids = defect.countOn
    .map((name) => (name.startsWith('$') ? named[name.slice(1)] : found[name]))
    .filter(Boolean);
  return {
    id: defect.id,
    found,
    named,
    countOn: ids,
    above: aboveOf(ids, parents),
    identifiers: Object.fromEntries(ids.map((id) => [id, identifiers[id] ?? null])),
  };
}

/** What a finding says that its words are matched in: its problem and its repair. */
export const textOf = (finding) => `${finding.problem ?? ''} ${finding.repair ?? ''}`;

/**
 * The distinct words of a defect's `match` a finding uses, matched as
 * written and ignoring case. The review eval's scorer
 * (scripts/eval/score.mjs) counts with it too.
 */
export const wordsIn = (match, finding) => new Set([...textOf(finding).matchAll(new RegExp(match, 'gi'))].map((hit) => hit[0].toLowerCase())).size;

const escape = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** How many of `identifiers` (G12, Sn6) a finding names, each as a word of its own. */
export const namedIn = (identifiers, finding) => identifiers.filter((identifier) => new RegExp(`(?<![\\w-])${escape(identifier)}(?![\\w-])`).test(textOf(finding))).length;

/**
 * For each finding, the plants it states: of those whose node it is on or
 * above, with two of their words, the ones whose words it uses most; at a
 * tie, those whose nodes it names by identifier most, then those it is on
 * before those it is above.
 */
function statedBy(plants, byId, findings) {
  const stated = new Map();
  for (const finding of findings) {
    const node = finding.node?.id;
    const reach = plants
      .map((plant) => {
        const on = plant.countOn.includes(node);
        const words = wordsIn(byId.get(plant.id).match, finding);
        const counts = words >= 2 && (on || (plant.above ?? []).includes(node));
        const identifiers = [...new Set(Object.values(plant.identifiers ?? {}).filter(Boolean))];
        return counts ? { id: plant.id, on, words, named: namedIn(identifiers, finding) } : null;
      })
      .filter(Boolean);
    let best = reach;
    for (const better of [(one) => one.words, (one) => one.named, (one) => Number(one.on)]) {
      const most = Math.max(0, ...best.map(better));
      best = best.filter((one) => better(one) === most);
    }
    stated.set(finding.id, new Set(best.map((one) => one.id)));
  }
  return stated;
}

/**
 * The plants with what is above their nodes in `tree`, the planted case,
 * when it is given: a record made before `above` was (run 1 of 10 December
 * 2026) has none, and one made since is climbed again by today's rule. The
 * identifiers are the tree's, as the challenger read them.
 */
export function placed(plants, tree) {
  if (!tree) return plants;
  return plants.map((plant) => ({
    ...plant,
    above: aboveOf(plant.countOn, tree.parents),
    identifiers: Object.fromEntries(plant.countOn.map((id) => [id, tree.nodes.get(id)?.identifier ?? plant.identifiers?.[id] ?? null])),
  }));
}

/**
 * The findings against the planted defects. For each defect planted: the
 * findings that count for it (those that state it, `statedBy`),
 * whether it was found, and whether any of them gave the kind of doubt the
 * key gives or one it accepts. The rest of the findings are listed for the
 * maintainer to judge as real, refuted or a duplicate. `judged` overrides:
 * `defects` by id (`found` or `missed`) and `findings` by id (`real`,
 * `refuted`, `duplicate`, or a defect's id when it is about that one).
 * `tree`, the planted case's (`treeOf`), places the plants in it (`placed`).
 */
export function score(key, recorded, findings, judged = {}, tree = undefined) {
  const plants = placed(recorded, tree);
  const byId = new Map(key.defects.map((defect) => [defect.id, defect]));
  const own = findings.filter((finding) => finding.status !== 'withdrawn');
  const claimed = new Map();
  const stated = statedBy(plants, byId, own);
  const defects = plants.map((plant) => {
    const defect = byId.get(plant.id);
    let candidates = own.filter((finding) => stated.get(finding.id).has(plant.id));
    // The maintainer's judgement of a finding wins over the words.
    candidates = candidates.filter((finding) => !judged.findings?.[finding.id] || judged.findings[finding.id] === plant.id);
    for (const finding of own) if (judged.findings?.[finding.id] === plant.id && !candidates.includes(finding)) candidates.push(finding);
    for (const finding of candidates) claimed.set(finding.id, [...(claimed.get(finding.id) ?? []), plant.id]);
    const verdict = judged.defects?.[plant.id] ?? (candidates.length > 0 ? 'found' : 'missed');
    return {
      id: plant.id,
      title: defect.title,
      doubt: defect.doubt,
      verdict,
      confirmed: Boolean(judged.defects?.[plant.id]),
      kindRight: candidates.some((finding) => finding.doubt === defect.doubt),
      kindAccepted: candidates.some((finding) => finding.doubt === defect.doubt || defect.also.includes(finding.doubt)),
      findings: candidates.map((finding) => finding.id),
      nodes: plant.identifiers,
    };
  });
  const others = own
    .filter((finding) => !claimed.has(finding.id))
    .map((finding) => ({
      id: finding.id,
      node: finding.node?.identifier ?? finding.node?.id ?? '?',
      doubt: finding.doubt ?? null,
      problem: finding.problem ?? '',
      repair: finding.repair ?? '',
      judged: judged.findings?.[finding.id] ?? null,
    }));
  const count = (verdict) => defects.filter((defect) => defect.verdict === verdict).length;
  const judgedAs = (what) => others.filter((finding) => finding.judged === what).length;
  return {
    planted: defects.length,
    found: count('found'),
    missed: count('missed'),
    kindRight: defects.filter((defect) => defect.verdict === 'found' && defect.kindRight).length,
    findings: own.length,
    withoutDoubt: own.filter((finding) => !finding.doubt).length,
    withoutRepair: own.filter((finding) => !finding.repair).length,
    others: { count: others.length, real: judgedAs('real'), refuted: judgedAs('refuted'), duplicate: judgedAs('duplicate'), unjudged: others.filter((finding) => !finding.judged).length },
    defects,
    rest: others,
  };
}

const cell = (text) => String(text).replace(/\\/g, '\\\\').replace(/\|/g, '\\|').replace(/\s+/g, ' ').trim();

/** The score as a Markdown page, for the write-up. */
export function markdown(result, title = 'Challenge trial: the score') {
  const lines = [
    `# ${title}`,
    '',
    `Planted ${result.planted}: found ${result.found}, missed ${result.missed}; the kind the key gives in ${result.kindRight} of those found.`,
    `Findings ${result.findings} in all (${result.withoutDoubt} with no kind of doubt, ${result.withoutRepair} with nothing to settle it); ` +
      `${result.others.count} not about a planted defect: ${result.others.real} real, ${result.others.refuted} refuted, ${result.others.duplicate} duplicate, ${result.others.unjudged} not judged yet.`,
    '',
    '| Defect | Kind | Verdict | Confirmed | Kind given | Findings | Nodes |',
    '|---|---|---|---|---|---|---|',
    ...result.defects.map(
      (defect) =>
        `| ${defect.id} ${cell(defect.title)} | ${defect.doubt} | ${defect.verdict} | ${defect.confirmed ? 'yes' : 'not yet'} | ${defect.kindRight ? 'as the key' : defect.kindAccepted ? 'accepted' : defect.findings.length ? 'other' : ''} | ${defect.findings.join(', ')} | ${cell(Object.values(defect.nodes).filter(Boolean).join(', '))} |`,
    ),
    '',
    '## The other findings',
    '',
    'Each to be judged real, refuted or a duplicate (or the id of the defect it is about) in the judgement file.',
    '',
    '| Finding | Node | Kind | Problem | Repair | Judged |',
    '|---|---|---|---|---|---|',
    ...result.rest.map((finding) => `| ${finding.id} | ${cell(finding.node)} | ${finding.doubt ?? ''} | ${cell(finding.problem)} | ${cell(finding.repair)} | ${finding.judged ?? ''} |`),
    '',
  ];
  return lines.join('\n');
}
