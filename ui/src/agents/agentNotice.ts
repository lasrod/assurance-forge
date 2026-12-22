// What an agent filed since the user last looked (DL8), as the notice says it:
// the findings and proposals that arrived, and the one View goes to. A mark
// ("found nothing") is said in the status bar only: it asks nothing of the
// user. Nothing here is kept: it is the page's, for this session.

import type { Review } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import type { ReviewReveal } from '../review/ReviewPanel';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A finding or a proposal an agent filed, as the shell said it. */
export interface AgentNews {
  /** The client as the shell gave it; put in words when shown. */
  client: string;
  kind: 'finding' | 'proposal';
  id: string;
  /** The finding's node, by its SACM id; null for a proposal. */
  node: string | null;
}

/** `news` with what was filed added, once by its id; a mark or an id-less filing adds nothing. */
export function withNews(news: readonly AgentNews[], filed: { client: string; kind: string; id: string | null; node: string | null }): AgentNews[] {
  if ((filed.kind !== 'finding' && filed.kind !== 'proposal') || !filed.id) return [...news];
  if (news.some((each) => each.kind === filed.kind && each.id === filed.id)) return [...news];
  return [...news, { client: filed.client, kind: filed.kind, id: filed.id, node: filed.node }];
}

/**
 * What of `news` the notice asks about: what the review shown holds and still
 * waits on the user, an open finding or an undecided proposal. One that has
 * not reached the review yet is asked about once it has; one the user has
 * dealt with otherwise is not.
 */
export function waitingNews(news: readonly AgentNews[], review: Review | null): AgentNews[] {
  if (!review) return [];
  return news.filter((each) =>
    each.kind === 'finding'
      ? review.findings.some((finding) => finding.id === each.id && finding.status.status === 'open')
      : review.proposals.some((proposal) => proposal.id === each.id && proposal.status.status === 'open'),
  );
}

/**
 * `news` without what the review holds and no longer waits on the user: a
 * finding resolved or gone, a proposal decided. One the review has not read
 * yet stays, to be asked about once it arrives.
 */
export function unsettledNews(news: readonly AgentNews[], review: Review | null): AgentNews[] {
  if (!review) return [...news];
  return news.filter((each) => {
    if (each.kind === 'finding') {
      const finding = review.findings.find((candidate) => candidate.id === each.id);
      return !finding || finding.status.status === 'open';
    }
    const proposal = review.proposals.find((candidate) => candidate.id === each.id);
    return !proposal || proposal.status.status === 'open';
  });
}

/** How a client and a node are shown, in the language shown now. */
export interface NewsNames {
  client: (client: string) => string;
  node: (node: string) => string;
}

/** What the notice says of `news`: the one thing, or how many from whom. */
export function noticeText(news: readonly AgentNews[], t: T, names: NewsNames): string {
  if (news.length === 0) return '';
  if (news.length === 1) {
    const [only] = news;
    const client = names.client(only.client);
    return only.kind === 'proposal'
      ? t('agentNoticeProposal', { client, id: only.id })
      : t('agentNoticeFinding', { client, id: only.id, node: only.node === null ? '' : names.node(only.node) });
  }
  const clients = new Set(news.map((each) => each.client));
  const client = clients.size === 1 ? names.client(news[0].client) : t('agentNoticeAgents');
  return t('agentNoticeMany', { client, count: news.length });
}

/**
 * Where View goes: the latest proposal, since it is what waits on the user's
 * decision, else the latest finding. Its node is selected; several are shown
 * under From agents, the rest beside it.
 */
export function noticeTarget(news: readonly AgentNews[]): ReviewReveal | null {
  const proposal = [...news].reverse().find((each) => each.kind === 'proposal');
  const pick = proposal ?? news[news.length - 1];
  if (!pick) return null;
  return news.length > 1 ? { kind: pick.kind, id: pick.id, select: true, filter: 'agents' } : { kind: pick.kind, id: pick.id, select: true };
}
