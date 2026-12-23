// The name of a case's review report and its Markdown (RR7, RR10): the
// case's file name without its SACM extension, then `.review.json` or
// `.review.md`. The desktop shell names them so too (af-desktop's
// `review_name`), beside the case.

const SACM_EXTENSIONS = ['.sacm.xmi', '.sacm.xml', '.xmi', '.sacm', '.xml'];

/** `brake.sacm` and `brake.sacm.xmi` give `brake.review.json` for `json`. */
export function reviewName(caseName: string, extension: 'json' | 'md'): string {
  return `${stem(caseName)}.review.${extension}`;
}

/** The findings exported (CR9 of the challenge round): `brake.sacm.xmi` gives `brake.findings.csv` for `csv`. */
export function findingsName(caseName: string, extension: 'md' | 'csv'): string {
  return `${stem(caseName)}.findings.${extension}`;
}

/** Export as CSV… of the Claims and evidence tab (#1330): `brake.sacm.xmi` gives `brake.claims-and-evidence.csv`. */
export function claimsEvidenceName(caseName: string): string {
  return `${stem(caseName)}.claims-and-evidence.csv`;
}

/** The case's file name without its SACM extension. */
function stem(caseName: string): string {
  // The first extension it ends with; a name that is only the extension is kept whole.
  const lower = caseName.toLowerCase();
  const suffix = SACM_EXTENSIONS.find((each) => lower.endsWith(each));
  const stripped = suffix ? caseName.slice(0, -suffix.length) : caseName;
  return stripped === '' ? caseName : stripped;
}
