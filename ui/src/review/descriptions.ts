// The ACPs' descriptions (R17), which a review holds as it holds a node
// (V14, #1397) though the diagram draws them as none: what they are called,
// and which have something filed on them.

import type { DiagramEdge, OutlineRow, Review } from '../core/Core';

/**
 * Each description by its SACM id, with the identifier it is called by:
 * those of the lines drawn, in the lines' order, then those only the review
 * names, as while another module is shown.
 */
export function descriptionNames(
  outline: readonly Pick<OutlineRow, 'id'>[],
  edges: readonly Pick<DiagramEdge, 'acps'>[],
  review: Pick<Review, 'findings' | 'marks' | 'assessments'> | null,
): Map<string, string> {
  const rows = new Set(outline.map((row) => row.id));
  const names = new Map<string, string>();
  // An ACP that names a goal, in this argument or another, has a row or a package.
  for (const acp of edges.flatMap((edge) => edge.acps)) {
    if (acp.package === null && !rows.has(acp.claim)) names.set(acp.claim, acp.label.text);
  }
  for (const { node, state } of filings(review)) {
    if (state.state !== 'orphaned' && node.kind === null && node.identifier !== null && !rows.has(node.id) && !names.has(node.id)) names.set(node.id, node.identifier);
  }
  return names;
}

/** Those of `described` with a finding, a mark or an assessment, in its order. */
export function describedFiled(review: Pick<Review, 'findings' | 'marks' | 'assessments'> | null, described: ReadonlyMap<string, string>): string[] {
  const filed = new Set(filings(review).map((each) => each.node.id));
  return [...described.keys()].filter((id) => filed.has(id));
}

const filings = (review: Pick<Review, 'findings' | 'marks' | 'assessments'> | null) =>
  review ? [...review.findings, ...review.marks, ...(review.assessments ?? [])] : [];
