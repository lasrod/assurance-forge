import type { Relinked, SaveResult } from '../core/Core';
import { isMessageKey, type MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A case saved, as the status line is told it (`useDocument`'s `saved`). */
export interface Saved {
  name: string;
  /** Handed over as a download (S7), not written to a file. */
  downloaded: boolean;
  relinked?: Relinked[];
  /** How the review's report fared after the case (SG5 of the agent save plan); absent when it had nothing to save. */
  review?: SaveResult;
}

/**
 * What the status line says of File ▸ Save: the case saved or downloaded
 * (S7), with the references a save elsewhere rewrote (SF8), and then the
 * review's report (SG5 of the agent save plan): saved or downloaded by
 * name, or not saved, with `reason`'s words for its code. The case is
 * saved either way: a review not saved is said as an error, as Save
 * Review's refusal is.
 */
export function savedWords(saved: Saved, t: T, reason: (code: string) => string): { text: string; tone?: 'error' } {
  const relinked = saved.relinked ?? [];
  const list = relinked.map((each) => t('relinkedPair', { from: each.from, to: each.to })).join(t('listSeparator'));
  const text =
    relinked.length > 0 ? t('savedRelinked', { name: saved.name, list }) : t(saved.downloaded ? 'downloaded' : 'saved', { name: saved.name });
  const review = saved.review;
  if (!review) return { text };
  if (review.result === 'saved') {
    return { text: text + t('sentenceJoin') + t(saved.downloaded ? 'reviewDownloaded' : 'reviewSaved', { name: review.name }) };
  }
  // A cancelled dialog has no reason to give.
  const why = review.result === 'refused' ? reason(review.code) : '';
  return { text: text + t('sentenceJoin') + t('reviewNotSaved', { reason: why }).trimEnd(), tone: 'error' };
}

/** Why the case was not saved, in words: a protected report or an `AF-SAVE-*` reason, naming `document` where given. */
export function saveReason(code: string, document: string | null | undefined, t: T): string {
  if (code === 'AF-REPORT-018') return t(code);
  return /^AF-SAVE-(00[1-9]|01[0-7])$/.test(code) && isMessageKey(code) ? t(code, { document: document ?? '' }) : code;
}

/**
 * What the status line says of an accept with Save when I accept a
 * proposal on (SG9 of the agent save plan): `accepted`, the accept's own
 * words, then the save's, as File ▸ Save says them. The accept was made
 * whatever the save says: a case not saved says why, as an error, as a
 * review not saved does.
 */
export function acceptedSavedWords(accepted: string, saved: SaveResult, t: T, reason: (code: string) => string): { text: string; tone?: 'error' } {
  if (saved.result === 'saved') {
    const words = savedWords({ name: saved.name, downloaded: false, relinked: saved.relinked, review: saved.review }, t, reason);
    return { text: accepted + t('sentenceJoin') + words.text, tone: words.tone };
  }
  if (saved.result === 'refused') {
    return { text: accepted + t('sentenceJoin') + t('saveRefused', { reason: saveReason(saved.code, saved.document, t) }), tone: 'error' };
  }
  return { text: accepted };
}

/**
 * Whether `said`, an accept's status, holds a save on accept (SG9) that
 * wrote less than was asked, the case or its review: what the status line
 * must say even when the accept's own status is not shown (another file
 * opened meanwhile, a later command on its way, the picture not read).
 */
export function saveNeedsSaying(said: { kind: string; saved?: SaveResult } | undefined): boolean {
  const saved = said?.kind === 'proposalAccepted' ? said.saved : undefined;
  if (!saved) return false;
  return saved.result === 'refused' || (saved.result === 'saved' && saved.review !== undefined && saved.review !== null && saved.review.result !== 'saved');
}

/**
 * The "Review not saved" item's tip: what keeps the review. File ▸ Save,
 * unless it cannot: a file open read-only refuses Save (#1027), and in the
 * browser a new case, or a browser that keeps nothing, has its report only
 * downloaded by Save (`Core.handedOver.keeps`); Save Review keeps it there.
 */
export function reviewModifiedTip(readOnly: boolean, saveKeeps: boolean): MessageKey {
  return readOnly || !saveKeeps ? 'reviewModifiedTipReadOnly' : 'reviewModifiedTip';
}

/**
 * A review report's refusal, or a save's, that the interface words: every
 * `AF-REPORT-*` code it has a message for, so a new one is never shown raw.
 */
export function isReportCode(code: string): code is MessageKey {
  return (/^AF-REPORT-\d{3}$/.test(code) || /^AF-SAVE-00[1-7]$/.test(code)) && isMessageKey(code);
}
