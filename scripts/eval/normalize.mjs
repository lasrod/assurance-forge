// Reads a saved review report (`<case>.review.json`, format
// assurance-forge-review) into one shape the eval scores, whichever shape
// the commit wrote:
//
// - `pass-marks`, before SCCG 0.12's review_result (L6): a finding cites a
//   list of guidelines, and a pass that found nothing has a mark.
// - `per-guideline`, once L6 lands: a finding cites one guideline, and each
//   guideline of a pass has its own assessment (finding, no_finding,
//   not_applicable, cannot_judge; D3).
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

const statement = (filedAgainst) => {
  const texts = filedAgainst?.statement;
  if (!Array.isArray(texts)) return null;
  return texts.find((text) => text?.lang === 'en')?.text ?? texts[0]?.text ?? null;
};

function finding(raw, guidelines) {
  return {
    id: raw.id ?? null,
    node: raw.node ?? null,
    identifier: raw.filedAgainst?.identifier ?? null,
    role: raw.filedAgainst?.role ?? null,
    statement: statement(raw.filedAgainst),
    pass: raw.pass ?? null,
    guidelines,
    guideline: guidelines.length === 1 ? guidelines[0] : null,
    problem: raw.problem ?? '',
    repair: raw.repair ?? null,
    state: raw.status?.state ?? null,
    sccgVersion: raw.sccgVersion ?? null,
  };
}

// Before 0.12: `guidelines` lists, and `marks` per pass.
const passMarks = {
  shape: 'pass-marks',
  reads: (report) => !Array.isArray(report.assessments) && (report.findings ?? []).every((raw) => raw.guideline === undefined),
  read(report) {
    const findings = (report.findings ?? []).map((raw) => finding(raw, Array.isArray(raw.guidelines) ? raw.guidelines : []));
    const coverage = (report.marks ?? []).map((mark) => ({
      node: mark.node ?? null,
      identifier: mark.filedAgainst?.identifier ?? null,
      pass: mark.pass ?? null,
      guideline: null,
      assessment: 'no_finding',
      via: 'mark',
    }));
    return { findings, coverage };
  },
};

// After L6 (provisional, from SCCG 0.12.0's review_result): a finding with
// one `guideline` (or, as saved before 0.12, a `guidelines` list), and
// `assessments`, one per guideline of a pass. A pass mark stays shorthand
// for no_finding on each of its guidelines (D3) and is read as such.
const perGuideline = {
  shape: 'per-guideline',
  reads: (report) => Array.isArray(report.assessments) || (report.findings ?? []).some((raw) => typeof raw.guideline === 'string'),
  read(report) {
    const findings = (report.findings ?? []).map((raw) =>
      finding(raw, typeof raw.guideline === 'string' ? [raw.guideline] : Array.isArray(raw.guidelines) ? raw.guidelines : []),
    );
    const coverage = [];
    for (const assessment of report.assessments ?? []) {
      const code = assessment.assessment ?? assessment.code ?? null;
      coverage.push({
        node: assessment.node ?? null,
        identifier: assessment.filedAgainst?.identifier ?? null,
        pass: assessment.pass ?? null,
        guideline: assessment.guideline ?? null,
        assessment: ASSESSMENTS.has(code) ? code : 'unknown',
        via: 'assessment',
      });
    }
    for (const mark of report.marks ?? []) {
      coverage.push({
        node: mark.node ?? null,
        identifier: mark.filedAgainst?.identifier ?? null,
        pass: mark.pass ?? null,
        guideline: null,
        assessment: 'no_finding',
        via: 'mark',
      });
    }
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
  const { findings: all, coverage } = reader.read(report);
  return {
    shape: reader.shape,
    version: report.version ?? null,
    sccgVersion: report.sccgVersion ?? null,
    findings: all.filter((entry) => !isWithdrawn(entry)),
    withdrawn: all.filter(isWithdrawn),
    coverage,
  };
}

// What one node's review holds in one pass: its findings (not those its
// reviewer withdrew, which stay in the report as withdrawn) and whether the
// pass is covered, by a finding, a mark, or an assessment of every
// guideline the pass names when `guidelines` is given.
export function passCoverage(normalized, { node, pass, guidelines = null }) {
  const samePass = (entry) => (entry.pass ?? null) === (pass ?? null) && entry.node === node;
  const findings = normalized.findings.filter((entry) => samePass(entry) && !isWithdrawn(entry));
  const coverage = normalized.coverage.filter(samePass);
  const marked = coverage.some((entry) => entry.via === 'mark');
  let assessed = null;
  if (guidelines) {
    const seen = new Set([...coverage.map((entry) => entry.guideline), ...findings.flatMap((entry) => entry.guidelines)]);
    assessed = guidelines.filter((guideline) => seen.has(guideline)).length;
  }
  const covered = findings.length > 0 || marked || (guidelines !== null && guidelines.length > 0 && assessed === guidelines.length);
  return { findings: findings.length, marked, assessed, covered };
}
