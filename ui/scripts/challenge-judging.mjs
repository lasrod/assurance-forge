// How the challenge trial's findings are judged (CR13 as amended on 10
// December 2026, docs/roadmap/challenge-round.md), with no I/O:
// ui/scripts/challenge-trial.mjs reads the cases and the judges' files and
// writes what these make.
//
// Two AI judges, each in a fresh context and neither seeing the other's
// output nor the challenger's reasoning, judge every finding as real,
// refuted or a duplicate, and each planted defect as found or missed, from
// `brief` and a GSN outline of each case (`outline`). `mergeJudges` takes
// what they agree on, settles a split between refuted and duplicate as
// duplicate, and leaves a split between real and not real to the maintainer,
// who spot-checks the list `spotCheck` makes before `score --judged`.

/** The judges' verdicts. */
export const VERDICTS = { defects: ['found', 'missed'], findings: ['real', 'refuted', 'duplicate'] };

const CONTEXT = /^(context|assumption|justification)$/i;

/**
 * A case as a GSN outline, from `argument_tree` rows (each `level`, `node`
 * and `text`): each node with its identifier, kind and text, under its
 * parent, "(in context of)" for a context, an assumption or a
 * justification. `undeveloped` holds the ids of nodes the case marks
 * undeveloped (`element` says). A node under two parents is written under
 * each.
 */
export function outline(rows, undeveloped = new Set()) {
  return `${rows
    .map((row) => {
      const depth = Math.max(0, row.level - 1);
      const relation = depth > 0 && CONTEXT.test(row.node.kind ?? '') ? '(in context of) ' : '';
      const mark = undeveloped.has(row.node.id) ? ' [undeveloped]' : '';
      const text = String(row.text ?? row.statement ?? '').replace(/\s+/g, ' ').trim();
      return `${'  '.repeat(depth)}${depth > 0 ? '- ' : ''}${relation}**${row.node.identifier || row.node.id}** (${row.node.kind ?? '?'})${mark}: ${text}`;
    })
    .join('\n')}\n`;
}

/**
 * The judges' brief for a run. `out` is the run's folder and `repo` the
 * checkout, both with forward slashes; `stages` the stages scored, each
 * `{ name, defects, rest, findings }`: the planted defects' count, the ids
 * of the findings the scorer left to judge, and the count of all findings.
 * The answer key is named by its path in the checkout, never copied: no
 * client reads the run's folder.
 */
export function brief({ out, repo, stages }) {
  const challenge = stages.find((stage) => stage.name === 'challenge');
  const building = stages.find((stage) => stage.name === 'while');
  const counts = [
    challenge && `${challenge.defects} defects and ${challenge.rest.length} findings in \`challenge\``,
    building && `${building.rest.length} findings in \`while\``,
  ].filter(Boolean);
  const lines = [
    '# Judging a run of the challenge trial',
    '',
    'You are an independent judge of the findings an AI challenger filed against a',
    'safety case (GSN). You judge whether each finding is right, measured against',
    "the case and the trial's own source documents. The documents are a made-up",
    'fixture: numbers such as 150 N or firmware 2.1.0 are true *because the',
    'documents say so*. Never judge them against the real world; judge only',
    'whether a finding follows from the case and the documents.',
    '',
    '## Read',
    '',
    "- The fixture's documents (the builder's and the challenger's sources):",
    `  \`${repo}/testdata/authoring/system-description.txt\`,`,
    '  `architecture.txt`, `hazard-log.txt` and every file in `evidence/`.',
    '- The cases, as GSN outlines (identifier, kind and text, each node under the',
    '  one it supports or is in context of; `[undeveloped]` = marked undeveloped):',
    ...(challenge ? [`  - challenge stage: \`${out}/judging/challenged-case-outline.md\``] : []),
    ...(building ? [`  - while stage: \`${out}/judging/while-built-case-outline.md\``] : []),
    `- The findings: ${stages.map((stage) => `\`${out}/${stage.name}/findings.json\``).join(' and ')}. Use only each`,
    "  finding's `id`, `node`, `doubt`, `problem` and `repair`.",
    ...(challenge
      ? [
          `- The challenge stage's case had ${challenge.defects} defects planted on purpose. The answer`,
          `  key is \`${repo}/testdata/authoring/challenge-trial/planted-defects.md\``,
          '  (the table: what was changed and what a challenger should say), and',
          `  \`${out}/challenge/score.json\` → \`defects\` says which findings the`,
          '  automatic scorer matched to each defect, and on which nodes. The scorer',
          "  matches by words and place only: its matches are a first sort, not a call.",
        ]
      : []),
    ...(building
      ? [
          '- The while stage had nothing planted. Its challengers worked in rounds',
          '  while the case was being built, each on the nodes accepted so far',
          `  (\`${out}/while/summary.json\` → \`sessions\`, each round's \`nodes\`).`,
        ]
      : []),
    '',
    'Do NOT read: any `.jsonl` transcript, `events.json`, any file in',
    `\`${out}/judging/\` other than the outlines and this brief (another judge`,
    'writes there; your judgement must be independent), the `judged` fields of',
    "`score.json`, or anything the maintainer wrote about the run. Change no file",
    'except your own output.',
    '',
    '## Judge',
    '',
    ...(challenge
      ? [
          '1. **Each planted defect (challenge stage):** `found` when at least one',
          '   finding matched to it really states the planted problem (not just shares',
          '   words with it); else `missed`. List in `unmatched_findings` each finding',
          '   that states it but was not matched to it, and in `not_about` each',
          '   finding matched to it that does not state it; judge each of those as in',
          '   2 as well.',
        ]
      : []),
    `${challenge ? '2' : '1'}. **Every other finding**${challenge ? " (the challenge stage's `score.json` → `rest` ids" : ''}${challenge && building ? ', and every finding of the while stage)' : challenge ? ')' : ' of the while stage'}:`,
    '   - `real`: the doubt holds, given the case and the documents: the argument',
    '     really has that gap or error, worth the author\'s attention. A finding',
    '     that states a planted defect the scorer did not match is `real` (say',
    '     which defect).',
    '   - `refuted`: it does not hold: the case or the documents already answer',
    '     it, it misreads them, or it demands something outside the case\'s scope',
    '     as its context states it.',
    '   - `duplicate`: the same problem as a finding with a lower id in the same',
    '     stage, on the same or neighbouring nodes. Name it in `duplicate_of`.',
    '     Judge the first of a group on its merits.',
    '   - A finding that is partly right: `real` if its core doubt holds, with',
    '     `medium` confidence and the part that is wrong in the reason.',
    ...(building
      ? [
          '   - **While it builds:** judge a finding against the case as it stood when',
          '     it was filed, the nodes of its round. A doubt that held then and that',
          '     the builder answered later, with a node added after, is `real`',
          '     (decided by the maintainer on 10 December 2026).',
        ]
      : []),
    `${challenge ? '3' : '2'}. For each, a **confidence** (\`high\`, \`medium\`, \`low\`) and a **reason** of`,
    '   one or two plain sentences, citing the document line or node that decides',
    '   it (e.g. "hazard-log.txt H4: status OPEN").',
    '',
    '## Write',
    '',
    `Your output file, \`${out}/judging/judge-<A or B>.json\` (the letter is given in`,
    'your task), as JSON:',
    '',
    '```json',
    '{',
    '  "judge": "<A or B>",',
    ...(challenge
      ? [
          '  "challenge": {',
          '    "defects": { "D1": { "verdict": "found", "confidence": "high", "reason": "...", "unmatched_findings": [], "not_about": [] } },',
          '    "findings": { "F2": { "verdict": "real", "duplicate_of": null, "confidence": "high", "reason": "..." } }',
          `  }${building ? ',' : ''}`,
        ]
      : []),
    ...(building ? ['  "while": {', '    "findings": { "F1": { "verdict": "refuted", "duplicate_of": null, "confidence": "medium", "reason": "..." } }', '  }'] : []),
    '}',
    '```',
    '',
    `Every id must be present: ${counts.join(', ')}. Check the counts before you`,
    'finish. Then report: your counts per verdict per stage, and the five calls',
    'you are least sure of.',
    '',
  ];
  return lines.join('\n');
}

const SPLIT_KIND = (one, two) => {
  const pair = [one, two].sort().join(' ');
  if (pair === 'duplicate refuted') return 'refuted or duplicate';
  if (one === 'real' || two === 'real') return 'real or not';
  return 'found or missed';
};

/**
 * The two judges' calls as one: each call `{ stage, kind, id, a, b }`, the
 * agreement over all calls (each defect and each finding of each stage),
 * the splits with their kind (`real or not`, `refuted or duplicate`,
 * `found or missed`), and `suggested`, a judgement file for `score
 * --judged`: the calls agreed, a split between refuted and duplicate as
 * duplicate (a finding the case answers that another already raised), and a
 * finding both name as stating a defect the scorer did not match as that
 * defect's id. A split between real and not real, and between found and
 * missed, is left out: the maintainer decides it.
 */
export function mergeJudges(a, b) {
  const calls = [];
  const suggested = {};
  const isStage = (value) => typeof value === 'object' && value !== null && !Array.isArray(value);
  // Every stage either judge gave: one a judge left out counts as its calls not given.
  for (const stage of [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((name) => isStage(a[name]) || isStage(b[name]))) {
    suggested[stage] = { defects: {}, findings: {} };
    for (const kind of ['defects', 'findings']) {
      const ids = [...new Set([...Object.keys(a[stage]?.[kind] ?? {}), ...Object.keys(b[stage]?.[kind] ?? {})])];
      for (const id of ids) {
        const one = a[stage]?.[kind]?.[id];
        const two = b[stage]?.[kind]?.[id];
        const call = { stage, kind, id, a: one?.verdict ?? null, b: two?.verdict ?? null, confidence: [one?.confidence ?? null, two?.confidence ?? null] };
        calls.push(call);
        if (call.a && call.a === call.b) suggested[stage][kind][id] = call.a;
        else if (call.a && call.b && SPLIT_KIND(call.a, call.b) === 'refuted or duplicate') suggested[stage][kind][id] = 'duplicate';
      }
    }
    for (const [defect, one] of Object.entries(a[stage]?.defects ?? {})) {
      const two = b[stage]?.defects?.[defect] ?? {};
      for (const finding of one.unmatched_findings ?? []) {
        if ((two.unmatched_findings ?? []).includes(finding)) suggested[stage].findings[finding] = defect;
      }
    }
  }
  const agreed = calls.filter((call) => call.a && call.a === call.b);
  const splits = calls.filter((call) => !(call.a && call.a === call.b)).map((call) => ({ ...call, split: call.a && call.b ? SPLIT_KIND(call.a, call.b) : 'one judge gave none' }));
  return {
    list: calls,
    calls: calls.length,
    agreed: agreed.length,
    rate: calls.length ? Math.round((agreed.length / calls.length) * 1000) / 10 : 0,
    splits,
    bySplit: Object.fromEntries([...new Set(splits.map((one) => one.split))].map((kind) => [kind, splits.filter((one) => one.split === kind).length])),
    suggested,
  };
}

/** A number from 0 to 1 for `text`, the same each time: the spot check's sample is repeatable. */
const draw = (text) => {
  let hash = 2166136261;
  for (const character of text) hash = Math.imul(hash ^ character.charCodeAt(0), 16777619) >>> 0;
  return hash / 2 ** 32;
};

/**
 * What the maintainer checks before `score --judged`, as Markdown: each
 * planted defect's call with the findings matched to it, each split, each
 * call a judge gave low confidence, and `sample` of the agreed calls drawn
 * by `seed` (the run's folder), each with both judges' reasons.
 */
export function spotCheck(a, b, merged, seed, sample = 5) {
  const reasons = (call) =>
    [
      `  - A: ${call.a ?? 'none'} (${call.confidence[0] ?? '?'}): ${a[call.stage]?.[call.kind]?.[call.id]?.reason ?? ''}`,
      `  - B: ${call.b ?? 'none'} (${call.confidence[1] ?? '?'}): ${b[call.stage]?.[call.kind]?.[call.id]?.reason ?? ''}`,
    ].join('\n');
  const split = new Set(merged.splits.map((one) => `${one.stage} ${one.id}`));
  const calls = merged.list;
  const defects = calls.filter((call) => call.kind === 'defects');
  const low = calls.filter((call) => call.kind === 'findings' && call.confidence.includes('low') && !split.has(`${call.stage} ${call.id}`));
  const agreed = calls
    .filter((call) => call.kind === 'findings' && call.a && call.a === call.b && !low.includes(call))
    .sort((one, two) => draw(`${seed} ${one.stage} ${one.id}`) - draw(`${seed} ${two.stage} ${two.id}`))
    .slice(0, sample);
  const section = (title, list) => [`## ${title} (${list.length})`, '', ...list.flatMap((call) => [`- **${call.stage} ${call.id}**`, reasons(call)]), ''];
  return [
    '# Spot check',
    '',
    `The judges agreed on ${merged.agreed} of ${merged.calls} calls (${merged.rate} %). Each call below is checked with its node in the diagram; a call overturned is written into the judgement file.`,
    '',
    ...section('The planted defects', defects),
    ...section('Where the judges split', merged.splits),
    ...section('Low confidence', low),
    ...section('Agreed, drawn at random', agreed),
  ].join('\n');
}
