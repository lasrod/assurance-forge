/** A timestamp from a report or browser storage can be finite but outside
 * the range Date can represent. Both Intl.format and toISOString throw then. */
export function storedDate(at: number): Date | null {
  if (!Number.isFinite(at)) return null;
  const date = new Date(at);
  return Number.isNaN(date.getTime()) ? null : date;
}
