// The maintainer's spot check of the judges (L9, #1397; docs/testing/review-eval.md,
// "The spot check"): 10 to 15 of the judges' rulings, each shown with the node's neighbourhood in the
// case as a tree, the finding, the defects the judges were asked about and
// each judge's answers. Written by the report stage beside the score, as
// judging/spot-check.html, self-contained, and judging/spot-check.json,
// which says which side and run each item is from. The page names neither:
// the maintainer checks the rulings blind too.
//
// The pick (decided on 19 December 2026): a sample of the rulings the third
// judge broke a tie on, settled or unresolved; for each defect the new
// version stopped finding, a finding of the old one that found it; the
// rulings a judge was unsure of; then rulings drawn at random from each
// side in turn, to `size` in all. They are then shuffled, as the order they
// were drawn in would tell the side (#1902). Drawn with the manifest's seed, so
// the same score gives the same pack. Pure.

import { generator } from './score.mjs';
import { caseOutline } from './judging.mjs';

export const SPOT_CHECK_SIZE = 12;
export const TIE_BROKEN_AT_MOST = 4;
export const UNSURE_AT_MOST = 3;
// The page's reason for a finding of a lost defect and for one drawn at
// random, the same for both: a lost defect's is always the old version's, so
// a reason of its own would tell the side to a reader who knows the pick.
export const SHOWN_NEUTRAL = 'Chosen for a defect it states, or drawn at random.';

const shuffled = (list, draw) => {
  const out = [...list];
  for (let at = out.length - 1; at > 0; at -= 1) {
    const other = Math.floor(draw() * (at + 1));
    [out[at], out[other]] = [out[other], out[at]];
  }
  return out;
};

// The items of the pack: [{ reason, shown, entry }], entry one of
// score.judged, `size` of them at most.
export function spotCheckPicks(score, { seed, size = SPOT_CHECK_SIZE }) {
  const draw = generator(seed);
  const judged = score.judged ?? [];
  const picks = [];
  const taken = new Set();
  const take = (entry, reason, shown = reason) => {
    if (taken.has(entry.item) || picks.length >= size) return false;
    taken.add(entry.item);
    picks.push({ reason, shown, entry });
    return true;
  };
  const tieBroken = shuffled(judged.filter((entry) => entry.state === 'settled' || entry.state === 'unresolved'), draw).slice(0, TIE_BROKEN_AT_MOST);
  for (const entry of tieBroken) {
    const split = entry.splitOn === 'defect' ? 'which defect it states' : 'upheld or refuted';
    take(entry, `Judges 1 and 2 split on ${split}; ${entry.state === 'settled' ? 'the third broke the tie' : 'the three have no majority'}.`);
  }
  const agreed = judged.filter((entry) => entry.state === 'agreed' || entry.state === 'settled');
  for (const flip of (score.flips ?? []).filter((one) => one.flip === 'lost')) {
    const found = shuffled(agreed.filter((entry) => entry.side === 'baseline' && entry.case === flip.case && entry.defect === flip.id), draw)[0];
    // spot-check.json keeps the whole reason; the page's tells no side.
    if (found) take(found, `The new version stopped finding ${flip.id}; this is a finding of the old one that the judges say states it.`, SHOWN_NEUTRAL);
  }
  let unsure = 0;
  for (const entry of shuffled(agreed.filter((one) => one.lowConfidence), draw)) {
    if (unsure >= UNSURE_AT_MOST) break;
    if (take(entry, 'A judge was unsure of this ruling.')) unsure += 1;
  }
  const pools = Object.fromEntries(['baseline', 'candidate'].map((side) => [side, shuffled(agreed.filter((entry) => entry.side === side), draw)]));
  for (let turn = 0; picks.length < size && (pools.baseline.length || pools.candidate.length); turn += 1) {
    const pool = pools[turn % 2 ? 'candidate' : 'baseline'];
    if (pool.length) take(pool.shift(), 'Drawn at random.', SHOWN_NEUTRAL);
  }
  return shuffled(picks, draw);
}

const escape = (text) => String(text ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const caseName = (path) => path.split('/').pop().replace(/\.sacm\.xmi$/, '');

function rulingText(entry) {
  if (entry.state === 'unresolved') return 'Unresolved: the three judges have no majority. Counted neither found nor false.';
  if (entry.defect) return `States ${entry.defect}.`;
  return `States no planted defect: ${entry.verdict}.`;
}

function answerText(answer) {
  return `${answer.defect === 'none' ? `none, ${answer.verdict}` : answer.defect} (${answer.confidence}): ${answer.reason ?? ''}`;
}

// The pack as one HTML page, with no script and nothing fetched. `cases`
// maps each case path to its frozen copy ({ xmi }), `keys` each case path
// to its key.
export function spotCheckHtml({ picks, cases, keys, title, note = '' }) {
  const items = picks.map(({ reason, shown = reason, entry }, at) => {
    const key = keys.get(entry.case);
    const asked = entry.shortlist.map((id) => key.defects.find((defect) => defect.id === id)).filter(Boolean);
    const tree = caseOutline(cases.get(entry.case).xmi, { focus: entry.node, near: 2 });
    return `<section>
<h2>${at + 1}. ${escape(caseName(entry.case))}, ${escape(entry.identifier ?? entry.node)}</h2>
<p class="why">${escape(shown)}</p>
<h3>Where it is</h3>
<pre>${escape(tree)}</pre>
<h3>The finding</h3>
<p><b>Problem:</b> ${escape(entry.problem)}</p>
<p><b>Repair:</b> ${escape(entry.repair ?? '(none given)')}</p>
<h3>The defects the judges were asked about</h3>
${asked.length ? `<ul>${asked.map((defect) => `<li><b>${escape(defect.id)}</b> (${escape(defect.guideline)}, on ${escape(defect.countOn.join(', '))}): ${escape(defect.say)}</li>`).join('')}</ul>` : '<p>None: the judges said only whether it is upheld or refuted.</p>'}
<h3>The ruling</h3>
<p class="ruling">${escape(rulingText(entry))}</p>
<ul>${entry.answers.map((answer, number) => `<li>Judge ${number + 1}: ${escape(answerText(answer))}</li>`).join('')}</ul>
<p class="yours">Your call: agree / overturn, and why.</p>
</section>`;
  });
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>${escape(title)}</title>
<style>
body { font: 15px/1.5 system-ui, sans-serif; max-width: 60rem; margin: 2rem auto; padding: 0 1rem; color: #1d1d1b; }
section { border-top: 1px solid #c8c8c0; padding: 1rem 0; }
pre { background: #f3f3ee; padding: .75rem; overflow-x: auto; font-size: 13px; white-space: pre-wrap; }
.why { color: #555; font-style: italic; }
.ruling { font-weight: 600; }
.yours { border: 1px dashed #999; padding: .5rem; }
</style>
</head>
<body>
<h1>${escape(title)}</h1>
<p>Each item is one ruling of the blind judges on a finding of the review eval: judges 1 and 2 judge every finding, and where they split a third breaks the tie, the majority of the three being the ruling. The page does not say which version or run filed it (spot-check.json beside it does). For each, say whether you agree with the ruling. If you overturn more than 2 of them, the judged measures are marked unreliable.</p>
${note ? `<p>${escape(note)}</p>` : ''}
<p>${picks.length} item(s): ${picks.filter(({ entry }) => entry.state === 'settled').length} where the third judge broke a tie, ${picks.filter(({ entry }) => entry.state === 'unresolved').length} where the three have no majority, ${picks.filter(({ entry }) => entry.state === 'agreed').length} where judges 1 and 2 agreed.</p>
${items.join('\n')}
</body>
</html>
`;
}

// Which side, run and finding each item of the pack is.
export function spotCheckIndex(picks) {
  return picks.map(({ reason, entry }, at) => ({ number: at + 1, item: entry.item, side: entry.side, case: entry.case, run: entry.run, node: entry.node, pass: entry.pass, finding: entry.id, reason, state: entry.state, defect: entry.defect, verdict: entry.verdict }));
}
