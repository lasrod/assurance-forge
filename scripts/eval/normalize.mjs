// Reads a saved review report (`<case>.review.json`, format
// assurance-forge-review) into one shape the eval scores, whichever shape
// the commit wrote:
//
// - `pass-marks`, before SCCG 0.12's review_result (L6): a finding cites a
//   list of guidelines, and a pass that found nothing has a mark.
// - `per-guideline`, a report with assessments (L6c): a finding cites one
//   guideline, and a guideline of a pass may have its own assessment
//   (no_finding, not_applicable, or cannot_judge with the package that
//   stopped it and a reason, or its state in earlier reports; D3), beside the pass marks.
//
// The shapes are readers in a list: L6 adds or corrects its own in
// READERS, and nothing else changes. Each finding comes out with
// `guidelines` (always a list) and `guideline` (its one guideline, or null
// when it cites several, as a finding from before 0.12 may: D2); coverage
// comes out as one entry per pass or per guideline assessed. A finding its
// reviewer withdrew (state `withdrawn`, report version 11 on; #997) stays in
// the report, but is not a finding: it is in `withdrawn`, never in
// `findings`, and covers no pass.

const ASSESSMENTS = new Set(['finding', 'no_finding', 'not_applicable', 'cannot_judge']);

// Fails closed: a report missing a field the eval counts by (a finding's
// id, node, pass, guidelines, problem or state; a mark's or assessment's
// node, pass and guideline; an assessment's code) is refused, never read
// with a default. Fields only shown (the identifier, the statement, the
// repair) are null when absent.
const refuse = (why, entry) => {
  throw new Error(`the review report ${why}: ${JSON.stringify(entry).slice(0, 200)}`);
};
const isPass = (entry) => entry !== null && typeof entry === 'object' && 'pass' in entry && (entry.pass === null || typeof entry.pass === 'string');
const isList = (value) => Array.isArray(value) && value.length > 0 && value.every((item) => typeof item === 'string');

const statement = (filedAgainst) => {
  const texts = filedAgainst?.statement;
  if (!Array.isArray(texts)) return null;
  return texts.find((text) => text?.lang === 'en')?.text ?? texts[0]?.text ?? null;
};

function finding(raw, guidelines) {
  if (typeof raw?.id !== 'string' || typeof raw.node !== 'string') refuse('has a finding without its id or node', raw);
  if (!isPass(raw)) refuse(`has finding ${raw.id} without its pass`, raw);
  if (!isList(guidelines)) refuse(`has finding ${raw.id} citing no guideline`, raw);
  if (typeof raw.problem !== 'string') refuse(`has finding ${raw.id} without its problem`, raw);
  if (typeof raw.status?.state !== 'string') refuse(`has finding ${raw.id} without its state`, raw);
  return {
    id: raw.id,
    node: raw.node,
    identifier: raw.filedAgainst?.identifier ?? null,
    role: raw.filedAgainst?.role ?? null,
    statement: statement(raw.filedAgainst),
    pass: raw.pass,
    guidelines,
    guideline: guidelines.length === 1 ? guidelines[0] : null,
    problem: raw.problem,
    repair: raw.repair ?? null,
    state: raw.status.state,
    sccgVersion: raw.sccgVersion ?? null,
  };
}

function mark(raw) {
  if (typeof raw?.node !== 'string' || !isPass(raw)) refuse('has a mark without its node or pass', raw);
  return { node: raw.node, identifier: raw.filedAgainst?.identifier ?? null, pass: raw.pass, guideline: null, assessment: 'no_finding', via: 'mark' };
}

const list = (report, name) => {
  if (!Array.isArray(report[name])) refuse(`has no ${name} list`, { [name]: report[name] });
  return report[name];
};

// Before 0.12: `guidelines` lists, and `marks` per pass.
const passMarks = {
  shape: 'pass-marks',
  reads: (report) => !('assessments' in report) && list(report, 'findings').every((raw) => raw?.guideline === undefined),
  read(report) {
    const findings = list(report, 'findings').map((raw) => finding(raw, raw.guidelines));
    const coverage = list(report, 'marks').map(mark);
    return { findings, coverage };
  },
};

// A report with assessments (L6c): a finding with one `guideline` (or a
// `guidelines` list, as the report writes it), and `assessments`, each a
// guideline of a node with its `code` and, for cannot_judge, `cannotJudge`
// with the package and reason or legacy state. A pass mark stays
// shorthand for no_finding on each of its guidelines not assessed otherwise
// (D3) and is read as such. `finding` is never an assessment (a finding is
// filed), and a code it does not know is refused.
const perGuideline = {
  shape: 'per-guideline',
  reads: (report) => 'assessments' in report || list(report, 'findings').some((raw) => raw?.guideline !== undefined),
  read(report) {
    const findings = list(report, 'findings').map((raw) => finding(raw, typeof raw?.guideline === 'string' ? [raw.guideline] : raw?.guidelines));
    const coverage = [];
    const seen = new Set();
    for (const assessment of list(report, 'assessments')) {
      if (typeof assessment?.node !== 'string' || !isPass(assessment) || typeof assessment.guideline !== 'string') refuse('has an assessment without its node, pass or guideline', assessment);
      const code = assessment.code;
      if (!ASSESSMENTS.has(code) || code === 'finding') refuse(`has an assessment ${JSON.stringify(code)} this reader does not know`, assessment);
      const key = JSON.stringify([assessment.node, assessment.pass, assessment.guideline]);
      if (seen.has(key)) refuse('has a repeated assessment', assessment);
      seen.add(key);
      const stopped = assessment.cannotJudge;
      if ((code === 'cannot_judge') !== (stopped !== undefined)) refuse('has a cannot_judge without its package, or a package on another code', assessment);
      if (stopped !== undefined) {
        const version = assessment.sccgVersion ?? report.sccgVersion;
        const legacy = typeof stopped?.state === 'string' && stopped.state.trim() && (version === undefined || /^0\.(?:[0-9]|1[0-3])\./.test(version));
        const current = stopped?.state === undefined && typeof stopped?.reason === 'string' && stopped.reason.trim();
        if (typeof stopped?.package !== 'string' || !stopped.package.trim() || !(legacy || current)) refuse('has a cannot_judge without its package or state (legacy) or reason', assessment);
      }
      coverage.push({
        node: assessment.node,
        identifier: assessment.filedAgainst?.identifier ?? null,
        pass: assessment.pass,
        guideline: assessment.guideline,
        assessment: code,
        cannotJudge: stopped === undefined ? null : stopped.state === undefined ? { package: stopped.package, reason: stopped.reason } : { package: stopped.package, state: stopped.state },
        via: 'assessment',
      });
    }
    for (const raw of list(report, 'marks')) coverage.push(mark(raw));
    return { findings, coverage };
  },
};

export const isWithdrawn = (entry) => entry.state === 'withdrawn';

// The newest first: the first that reads a report reads it.
export const READERS = [perGuideline, passMarks];

export function normalizeReport(report, readers = READERS) {
  if (!report || report.format !== 'assurance-forge-review') {
    throw new Error(`not a review report: format ${JSON.stringify(report?.format)}`);
  }
  const reader = readers.find((candidate) => candidate.reads(report));
  if (!reader) throw new Error(`no reader for review report version ${report.version}`);
  if (typeof report.version !== 'number' || typeof report.sccgVersion !== 'string') throw new Error('the review report has no version or sccgVersion');
  const { findings: all, coverage } = reader.read(report);
  return {
    shape: reader.shape,
    version: report.version,
    sccgVersion: report.sccgVersion,
    findings: all.filter((entry) => !isWithdrawn(entry)),
    withdrawn: all.filter(isWithdrawn),
    coverage,
  };
}

// What one node's review holds in one pass: its findings (not those its
// reviewer withdrew, which stay in the report as withdrawn) and whether the
// pass is covered, by a finding, a mark, or an assessment of every
// guideline the pass names when `guidelines` is given; and the guidelines
// assessed cannot_judge (L6c), with the package that stopped each.
export function passCoverage(normalized, { node, pass, guidelines = null }) {
  if (pass !== null && typeof pass !== 'string') throw new Error(`a pass is its id or null, not ${JSON.stringify(pass)}`);
  const samePass = (entry) => entry.pass === pass && entry.node === node;
  const findings = normalized.findings.filter((entry) => samePass(entry) && !isWithdrawn(entry));
  const coverage = normalized.coverage.filter(samePass);
  const marked = coverage.some((entry) => entry.via === 'mark');
  let assessed = null;
  if (guidelines) {
    const seen = new Set([...coverage.map((entry) => entry.guideline), ...findings.flatMap((entry) => entry.guidelines)]);
    assessed = guidelines.filter((guideline) => seen.has(guideline)).length;
  }
  const covered = findings.length > 0 || marked || (guidelines !== null && guidelines.length > 0 && assessed === guidelines.length);
  const cannotJudge = coverage.filter((entry) => entry.assessment === 'cannot_judge').map((entry) => ({ guideline: entry.guideline, ...entry.cannotJudge }));
  return { findings: findings.length, marked, assessed, covered, cannotJudge };
}
