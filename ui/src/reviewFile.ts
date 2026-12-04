// The name of a case's review report and its Markdown (RR7, RR10): the
// case's file name without its SACM extension, then `.review.json` or
// `.review.md`. The desktop shell names them so too (af-desktop's
// `review_name`), beside the case.

const SACM_EXTENSIONS = ['.sacm.xmi', '.sacm.xml', '.xmi', '.sacm', '.xml'];

/** `brake.sacm` and `brake.sacm.xmi` give `brake.review.json` for `json`. */
export function reviewName(caseName: string, extension: 'json' | 'md'): string {
  // The first extension it ends with; a name that is only the extension is kept whole.
  const lower = caseName.toLowerCase();
  const suffix = SACM_EXTENSIONS.find((each) => lower.endsWith(each));
  const stripped = suffix ? caseName.slice(0, -suffix.length) : caseName;
  const stem = stripped === '' ? caseName : stripped;
  return `${stem}.review.${extension}`;
}
