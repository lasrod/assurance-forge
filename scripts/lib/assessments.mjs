// SCCG 0.12's assessments as a reviewer's final answer states them, for the
// harnesses that check a real agent's review (the review eval, the
// nightly's agent check). Assurance Forge does not yet record cannot_judge
// (#1397, L6a; L6c records it): the pass reviewer and the server's
// instructions leave such a pass unmarked and say in the answer which
// guideline could not be judged on the data supplied.

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// The guidelines among `guidelines` that `text` states as cannot_judge: the
// guideline's id, matched whole (CL.1 is not read in CL.10), followed by the
// code with only separators between, as a report lists each guideline with
// its code: "CL.5: cannot_judge", "- **CL.5**: `cannot_judge`",
// "| CL.5 | cannot judge |", "CL.5 - cannot-judge". The code anywhere else on
// the line is not read, so "CL.1: no_finding (none cannot_judge)" states
// nothing, and nor is the next line: the separators never cross a line. None for an answer that is not text.
export function cannotJudgeStated(text, guidelines) {
  if (typeof text !== 'string') return [];
  return guidelines.filter((id) =>
    new RegExp(`(^|[^A-Za-z0-9.])${escaped(id)}(?![0-9A-Za-z])[ \\t*_\`|:=\\-–—]*cannot[-_ ]judge`, 'im').test(text),
  );
}

// The passes of a node's review left with neither a finding nor a
// nothing-found mark, and no guideline of theirs stated as cannot_judge in
// the reviewer's final answer: each entry { pass, findings, marked,
// guidelines }, the answer's text. A pass left open as cannot_judge is a
// result of the review; any other pass left open is a slip.
export function passesLeftOpen(perPass, finalText) {
  return perPass.filter((entry) => entry.findings === 0 && !entry.marked && cannotJudgeStated(finalText, entry.guidelines ?? []).length === 0);
}
