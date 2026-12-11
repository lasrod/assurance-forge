import type { Relinked, SaveResult } from './core/Core';
import { isMessageKey, type MessageKey } from './i18n/messages';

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
  const list = relinked.map((each) => t('relinkedPair', { from: each.from, to: each.to })).join(', ');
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
