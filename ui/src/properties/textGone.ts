// Whether the text a field writes is gone from the case (S11, #1775): one not
// applied is asked about until then, and a field not found, or not found in
// time, does not say it.

import type { Core } from '../core/Core';
import { coveredRows } from './Covers';
import type { FieldPlace } from './keptDraft';

/**
 * Asks the core whether the case has no such text any more: what the fields
 * of `place` are of, or the part of it the text is of (`textNamed`), is not
 * there. False where the core does not say.
 */
export async function textGone(core: Core, { whose, what, id }: FieldPlace): Promise<boolean> {
  // The pattern's own texts are there as long as the file is.
  if (id.startsWith('pattern-topic-')) return false;
  if (/^(glossary|pattern-parameter)-/.test(id)) {
    const glossary = await core.glossary();
    return glossary !== null && !glossary.packages.some((each) => each.id === whose || [...each.terms, ...each.categories].some((one) => one.id === whose));
  }
  if (id.startsWith('package-')) return !(await core.packages()).some((each) => each.id === whose);
  const element = await core.element(whose);
  if (element === null) return (await core.relationship(whose)) === null;
  const [text, part, covered] = JSON.parse(what) as [string, string?, string?];
  // The text itself, or one of a part still to be made.
  if (part === undefined || part === null) return false;
  if (text === 'description') return !element.furtherDescriptionKeys.includes(part);
  const row = (await core.evidence())?.rows.find((each) => each.id === whose);
  if (row === undefined) return false;
  if (!row.cites.some((each) => each.id === part)) return true;
  if (covered === undefined) return false;
  const report = row.artifacts.find((each) => each.artifact === part);
  return report !== undefined && !coveredRows(report.covers).some((each) => each.id === covered);
}
