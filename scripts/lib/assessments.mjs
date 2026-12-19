// SCCG 0.12's assessments as a reviewer's final answer states them, for the
// harnesses that check a real agent's review (the review eval, the
// nightly's agent check). Assurance Forge does not yet record cannot_judge
// (#1397, L6a; L6c records it): the pass reviewer and the server's
// instructions leave such a pass unmarked and say in the answer which
// guideline could not be judged, and which package stopped it.

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

// The packages of a packet that can stop a judgement: a partial one (SCCG's
// when_partial: a judgement that needs the whole list is not possible), and
// a required one not implemented or withheld. An empty package tells the
// review the case has nothing there, which it may rely on, and an optional
// one not implemented never silences a guideline (when_unavailable), so
// neither stops one. From a packet's data_packages, each { id, state,
// required }.
export function stoppingPackages(dataPackages) {
  return (dataPackages ?? [])
    .filter((one) => one.state === 'partial' || (one.required === true && (one.state === 'not_implemented' || one.state === 'withheld')))
    .map((one) => one.id);
}

// The guidelines among `guidelines` that `text` states as cannot_judge: on
// one line, the guideline's id, matched whole (CL.1 is not read in CL.10),
// followed by the code with only separators between, as a report lists
// each guideline with its code: "CL.5: cannot_judge", "- **CL.5**:
// `cannot_judge`", "| CL.5 | cannot judge |", "CL.5 - cannot-judge"; and on
// the same line one of `packages`, the packet's packages that can stop a
// judgement (stoppingPackages), as SCCG's cannot_judge names the package
// that stopped it. The code anywhere else is not read, so "CL.1: no_finding
// (none cannot_judge)" states nothing, nor does a line that names no
// package the packet sent unavailable. None for an answer that is not text.
export function cannotJudgeStated(text, guidelines, packages) {
  if (typeof text !== 'string') return [];
  const lines = text.split(/\r?\n/);
  const namesPackage = (line) => packages.some((id) => new RegExp(`(^|[^A-Z0-9_])${escaped(id)}(?![A-Z0-9_])`).test(line));
  return guidelines.filter((id) => {
    const stated = new RegExp(`(^|[^A-Za-z0-9.])${escaped(id)}(?![0-9A-Za-z])[ \\t*_\`|:=\\-–—]*cannot[-_ ]judge`, 'i');
    return lines.some((line) => stated.test(line) && namesPackage(line));
  });
}

// The passes of a node's review left with neither a finding nor a
// nothing-found mark, and no guideline of theirs stated as cannot_judge in
// the reviewer's final answer: each entry { pass, findings, marked,
// guidelines }, the answer's text, and the packet's packages that can stop
// a judgement. A pass left open as cannot_judge is a result of the review;
// any other pass left open is a slip.
export function passesLeftOpen(perPass, finalText, packages) {
  return perPass.filter((entry) => entry.findings === 0 && !entry.marked && cannotJudgeStated(finalText, entry.guidelines ?? [], packages).length === 0);
}
