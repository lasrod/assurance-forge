// SCCG 0.12's assessments, for the harnesses that check a real agent's
// review (the review eval, the nightly's agent check).
//
// Assurance Forge records them (#1397, L6c): a saved review report
// holds `assessments` where any were made, each guideline of a node with its code,
// a cannot_judge with the package that stopped it and the reviewer's reason
// (`cannotJudge`); an open finding is its guideline's `finding`, and a pass's
// nothing-found mark `no_finding` for each guideline not assessed otherwise.
// `reportAssessments` reads them. A build before L6c (the review eval's
// 0.11 baseline) has no `assess`: its pass reviewer left a pass it could not
// judge whole unmarked and said so in its answer, which `cannotJudgeStated`
// reads (L6a).

const escaped = (text) => text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

export const beforeContractFive = (version) => /^0\.(?:[0-9]|1[0-3])(?:\.|$)/.test(version);

// Contract 5 permits any supporting package, including an available one.
// USER_REVIEW_INTENT is a Forge addition outside the profile.
export function stoppingPackages(dataPackages, version) {
  const legacy = beforeContractFive(version);
  return (dataPackages ?? [])
    .filter(({ id }) => !id.startsWith('SELECTED_') && id !== 'USER_REVIEW_INTENT')
    .filter(({ state, required }) => !legacy || state === 'partial' || (required === true && ['not_implemented', 'withheld'].includes(state)))
    .map(({ id }) => id);
}

const nonblank = (value) => typeof value === 'string' && value.trim().length > 0;

// Check the whole report before grouping by pass. A guideline can move
// between passes, and its assessment keeps the version it was filed under.
export function checkedAssessments(assessments = [], version) {
  if (!Array.isArray(assessments)) throw new Error('the review report has no list of assessments');
  const seen = new Set();
  for (const entry of assessments) {
    const refuse = (why) => {
      throw new Error(`the review report ${why}: ${JSON.stringify(entry)?.slice(0, 200)}`);
    };
    if (!nonblank(entry?.node) || (entry.pass !== null && !nonblank(entry.pass)) || !nonblank(entry.guideline)) refuse('has an assessment without its node, pass or guideline');
    const { code, cannotJudge: stopped } = entry;
    if (!['no_finding', 'not_applicable', 'cannot_judge'].includes(code)) refuse(`has an assessment ${JSON.stringify(code)} this reader does not know`);
    const key = JSON.stringify([entry.node, entry.guideline]);
    if (seen.has(key)) refuse('has a repeated assessment');
    seen.add(key);
    if ((code === 'cannot_judge') !== (stopped !== undefined)) refuse('has a cannot_judge without its package, or a package on another code');
    if (stopped !== undefined) {
      const filed = entry.sccgVersion ?? version;
      const legacy = beforeContractFive(filed) || (filed === undefined && stopped?.state !== undefined);
      const valid = legacy
        ? nonblank(stopped?.state) && (stopped.reason === undefined || nonblank(stopped.reason))
        : stopped?.state === undefined && nonblank(stopped?.reason);
      if (!nonblank(stopped?.package) || !valid) refuse('has a cannot_judge without its package or state (legacy) or reason');
    }
  }
  return assessments;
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
// `cannotJudge` lists each cannot_judge with its package and reason, as the
// report recorded them. A report without assessments
// reads by its findings and marks alone.
export function reportAssessments(report, { node, pass, guidelines }) {
  if (!Array.isArray(guidelines) || !guidelines.length || !guidelines.every((id) => typeof id === 'string' && id.trim())) {
    throw new Error(`pass ${pass ?? '(the one pass)'} names no guidelines`);
  }
  const samePass = (entry) => entry?.node === node && (entry.pass ?? null) === pass;
  const current = new Set(guidelines);
  const open = (report?.findings ?? [])
    .filter((finding) => finding.node === node && finding.status?.state === 'open')
    .map((finding) => (typeof finding.guideline === 'string' ? [finding.guideline] : (finding.guidelines ?? [])))
    .filter((ids) => ids.some((id) => current.has(id)));
  const cited = new Set(open.flat());
  const assessments = checkedAssessments(report?.assessments, report?.sccgVersion);
  const own = new Map(assessments.filter(samePass).map((assessment) => [assessment.guideline, assessment]));
  const marked = (report?.marks ?? []).some(samePass);
  const codes = new Map();
  const cannotJudge = [];
  for (const guideline of guidelines) {
    const assessment = own.get(guideline);
    if (cited.has(guideline)) codes.set(guideline, 'finding');
    else if (assessment) {
      codes.set(guideline, assessment.code);
      if (assessment.code === 'cannot_judge') {
        const { package: id, state, reason } = assessment.cannotJudge;
        cannotJudge.push({ guideline, package: id, ...(state !== undefined && { state }), ...(reason !== undefined && { reason }) });
      }
    } else if (marked) codes.set(guideline, 'no_finding');
  }
  return { codes, left: guidelines.filter((guideline) => !codes.has(guideline)), cannotJudge, findings: open.length, marked };
}

// Whether a build's pass reviewer records assessments (L6c): it may call
// `assess`, by af-mcp's name under any server.
export const recordsAssessments = (tools) => (tools ?? []).some((tool) => tool === 'assess' || String(tool).endsWith('__assess'));
