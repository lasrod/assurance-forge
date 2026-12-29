// The recovery copies offered when a file opens (plan decision R5): the
// file's own first, then each copy an earlier session left and the shell set
// aside, newest first, each once the one before it is answered (#1088): in
// the desktop beside the file (#1062), in the browser one it could not read
// when the file was opened (#1747).

import type { FoundRecovery, KeepResult, Recovery } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import type { OfferedRecovery } from './RecoveryDialog';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A copy there but not read just now: left where it is, offered again when the file is next opened (#1106). */
export const RECOVER_NOT_READ = 'AF-RECOVER-007';

/** The copy could not be written, or the keep got no answer at all (#1767). */
export const RECOVER_NOT_WRITTEN = 'AF-RECOVER-004';

/** The browser did not answer whether it holds a copy of the file, or one set aside (#1747): one there is kept, and offered at the next open. */
export const RECOVER_NOT_KNOWN = 'AF-RECOVER-010';

/** Another window, or tab, at work keeps a copy of changes to the file, which is not offered while it is (#1828). */
export const RECOVER_AT_WORK = 'AF-RECOVER-011';

/** AF-REPORT-019: the browser did not answer of the reviews it keeps from Save (#1821). */
export const REPORT_NOT_READ = 'AF-REPORT-019';

/** The copies beside the file are behind a link to another computer, which the desktop does not follow: not used. */
export const RECOVER_ELSEWHERE = 'AF-RECOVER-013';

/** The review's report beside the file is (AF-REPORT-020): not offered. */
export const REPORT_ELSEWHERE = 'AF-REPORT-020';

/** The file was opened through a link into another folder, and has relative references (#1901): the desktop's, said once as it opens. */
export const OPENED_THROUGH_LINK = 'AF-OPEN-007';

/** What the question shows of a copy found; `earlier` for one set aside by an earlier session. */
export function offeredOf(found: Extract<FoundRecovery, { result: 'found' }>, earlier: boolean): OfferedRecovery {
  return {
    name: found.name,
    writtenAt: found.writtenAt,
    baseMatches: found.baseMatches,
    findings: found.findings,
    proposals: found.proposals,
    marks: found.marks,
    requests: found.requests,
    decisions: found.decisions,
    suggestions: found.suggestions,
    reviewOfOtherFile: found.reviewOfOtherFile,
    earlier,
  };
}

/**
 * An `AF-RECOVER-*` code in words, as a reason a copy was set aside or not
 * kept; another code as it is. Not AF-RECOVER-007, a copy not read just
 * now, which {@link unreadableSaid} says in words of its own.
 */
export function recoveryReason(code: string, t: T): string {
  return /^AF-RECOVER-0(0[1-68]|1[23])$/.test(code) ? t(code as MessageKey) : code;
}

/**
 * What the status says of the copies found that cannot be read, by their
 * codes (R7, #1106, #1116): first those set aside, how many, with the first
 * one's reason; then those not read just now (AF-RECOVER-007), how many,
 * kept to be offered again, wherever they came among the codes; or, in the
 * browser, that it did not answer of any more (AF-RECOVER-010); last, that
 * it did not of the reviews it keeps (AF-REPORT-019); on the desktop, what
 * beside the file is behind a link to another computer and not used
 * (AF-RECOVER-013, AF-REPORT-020); that another window has changes not
 * saved (AF-RECOVER-011); and that the file was opened through a link into
 * another folder (AF-OPEN-007). Null for none.
 */
export function unreadableSaid(codes: readonly string[], t: T): string | null {
  const own: Partial<Record<string, MessageKey>> = {
    [RECOVER_ELSEWHERE]: 'recoveryElsewhere',
    [REPORT_NOT_READ]: 'reviewNotKnown',
    [REPORT_ELSEWHERE]: 'reviewElsewhere',
    [RECOVER_AT_WORK]: 'recoveryAtWork',
    [OPENED_THROUGH_LINK]: 'openedThroughLink',
  };
  const copies = copiesSaid(codes.filter((code) => !own[code]), t);
  const others = Object.entries(own).flatMap(([code, key]) => (key && codes.includes(code) ? [t(key)] : []));
  return [copies, ...others].reduce((said, next) => (said === null || next === null ? (said ?? next) : t('recoveryUnreadableBoth', { setAside: said, notRead: next })), null);
}

function copiesSaid(codes: readonly string[], t: T): string | null {
  const setAside = codes.filter((code) => code !== RECOVER_NOT_READ && code !== RECOVER_NOT_KNOWN);
  const notRead = codes.filter((code) => code === RECOVER_NOT_READ).length;
  const first = setAside[0];
  const aside =
    first === undefined
      ? null
      : setAside.length === 1
        ? t('recoverySetAside', { reason: recoveryReason(first, t) })
        : t('recoverySetAsideMany', { count: setAside.length, reason: recoveryReason(first, t) });
  const kept = codes.includes(RECOVER_NOT_KNOWN) ? t('recoveryNotKnown') : notRead === 0 ? null : notRead === 1 ? t('recoveryNotRead') : t('recoveryNotReadMany', { count: notRead });
  if (aside !== null && kept !== null) return t('recoveryUnreadableBoth', { setAside: aside, notRead: kept });
  return aside ?? kept;
}

/**
 * Whether the user is asked about a copy the shell refused with `code`, to
 * keep or to discard (decided by the maintainer on 27 December 2026, #1783):
 * one this version cannot read, set aside; not one not read just now, nor
 * what is no copy at all, a folder under its name say.
 */
export const asksToDiscard = (code: string): boolean => /^AF-RECOVER-00[235]$/.test(code);

/** The next copy to offer, or the code of one to ask about discarding, and the codes of those passed on the way, each said (R7). */
export interface NextOffer {
  offered: OfferedRecovery | null;
  refused: string | null;
  unreadable: string[];
}

/**
 * The next copy set aside of the file to offer, asked of the shell once the
 * copy before it is answered or there was none: none
 * while a copy is undecided, nor once one is restored. One that cannot be
 * read is asked about first (`asksToDiscard`), or said by its code and the
 * next asked for after it: one not read
 * now (AF-RECOVER-007) is left in place, to be offered again at the next
 * open; one that can never be read (AF-RECOVER-008) is set aside.
 */
export async function nextOffer(recovery: Pick<Recovery, 'next'>): Promise<NextOffer> {
  const unreadable: string[] = [];
  if (!recovery.next) return { offered: null, refused: null, unreadable };
  // Each answer is a copy fewer: the shell sets each aside or offers it.
  for (;;) {
    const said = await recovery.next();
    if (said === null) return { offered: null, refused: null, unreadable };
    if (said.result === 'found') return { offered: offeredOf(said, true), refused: null, unreadable };
    if (asksToDiscard(said.code)) return { offered: null, refused: said.code, unreadable };
    unreadable.push(said.code);
  }
}

/**
 * What the status says of a keep (R8, #1088): a copy refused, once
 * (`notKeptSaid`), while its request is still the `current` one, or an
 * another copy there, or one that could not be deleted (#1795), whatever
 * request came since: the shell says those once, and the copy is there all
 * the same.
 */
export function keepSaid(
  kept: KeepResult,
  notKeptSaid: boolean,
  current = true,
): { kind: 'recoveryEarlierSetAside' } | { kind: 'recoveryNotKept'; code: string } | { kind: 'recoveryNotRemoved'; name: string } | null {
  if (kept.result === 'setAside') return { kind: 'recoveryEarlierSetAside' };
  if (kept.result === 'notRemoved') return { kind: 'recoveryNotRemoved', name: kept.name };
  if (kept.result === 'refused' && !notKeptSaid && current) return { kind: 'recoveryNotKept', code: kept.code };
  return null;
}
