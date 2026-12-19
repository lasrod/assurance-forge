// SCCG 0.12's assessments, for the harnesses that check a real agent's
// review (the review eval, the nightly's agent check).
//
// Assurance Forge records them (#1397, L6c): a saved review report of
// version 14 on holds `assessments`, each guideline of a node with its code,
// a cannot_judge with the package that stopped it and that package's state
// (`cannotJudge`); an open finding is its guideline's `finding`, and a pass's
// nothing-found mark `no_finding` for each guideline not assessed otherwise.
// `reportAssessments` reads them. A build before L6c (the review eval's
// 0.11 baseline) has no `assess`: its pass reviewer left a pass it could not
// judge whole unmarked and said so in its answer, which `cannotJudgeStated`
// reads (L6a).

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

// For a build before L6c (see above): the passes of a node's review left
// with neither a finding nor a nothing-found mark, and no guideline of
// theirs stated as cannot_judge in the reviewer's final answer: each entry { pass, findings, marked,
// guidelines }, the answer's text, and the packet's packages that can stop
// a judgement. A pass left open as cannot_judge is a result of the review;
// any other pass left open is a slip.
export function passesLeftOpen(perPass, finalText, packages) {
  return perPass.filter((entry) => entry.findings === 0 && !entry.marked && cannotJudgeStated(finalText, entry.guidelines ?? [], packages).length === 0);
}

// How each guideline of `guidelines`, of pass `pass` (null for a profile
// with none) of `node`, stands in a saved review report (D3 of the SCCG
// 0.12 plan): `finding` where a finding of the node still open cites it,
// otherwise its own assessment's code, otherwise `no_finding` where the pass
// is marked as having found nothing; a guideline with none is in `left`.
// `cannotJudge` lists each cannot_judge with its package and state, as the
// report recorded them. A report before version 14 has no assessments, and
// reads by its findings and marks alone.
export function reportAssessments(report, { node, pass, guidelines }) {
  const samePass = (entry) => entry?.node === node && (entry.pass ?? null) === pass;
  const open = (report?.findings ?? []).filter((finding) => samePass(finding) && finding.status?.state === 'open');
  const cited = new Set(open.flatMap((finding) => (typeof finding.guideline === 'string' ? [finding.guideline] : (finding.guidelines ?? []))));
  const own = new Map((report?.assessments ?? []).filter(samePass).map((assessment) => [assessment.guideline, assessment]));
  const marked = (report?.marks ?? []).some(samePass);
  const codes = new Map();
  const cannotJudge = [];
  for (const guideline of guidelines) {
    const assessment = own.get(guideline);
    if (cited.has(guideline)) codes.set(guideline, 'finding');
    else if (assessment && typeof assessment.code === 'string') {
      codes.set(guideline, assessment.code);
      if (assessment.code === 'cannot_judge') cannotJudge.push({ guideline, package: assessment.cannotJudge?.package ?? null, state: assessment.cannotJudge?.state ?? null });
    } else if (marked) codes.set(guideline, 'no_finding');
  }
  return { codes, left: guidelines.filter((guideline) => !codes.has(guideline)), cannotJudge, findings: open.length, marked };
}

// Whether a build's pass reviewer records assessments (L6c): it may call
// `assess`, by af-mcp's name under any server.
export const recordsAssessments = (tools) => (tools ?? []).some((tool) => tool === 'assess' || String(tool).endsWith('__assess'));
