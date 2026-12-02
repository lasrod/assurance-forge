// What an agent filed since the user last looked (DL8), as the notice says it:
// the findings and proposals that arrived, and the one View goes to. A mark
// ("found nothing") is said in the status bar only: it asks nothing of the
// user. Nothing here is kept: it is the page's, for this session.

import type { MessageKey } from './i18n/messages';
import type { ReviewReveal } from './ReviewPanel';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A finding or a proposal an agent filed, with its node in words. */
export interface AgentNews {
  client: string;
  kind: 'finding' | 'proposal';
  id: string;
  /** The node's name for a finding, as the status says it; empty for a proposal. */
  node: string;
}

/** `news` with what was filed added, once by its id; a mark or an id-less filing adds nothing. */
export function withNews(news: readonly AgentNews[], filed: { client: string; kind: string; id: string | null; node: string }): AgentNews[] {
  if ((filed.kind !== 'finding' && filed.kind !== 'proposal') || !filed.id) return [...news];
  if (news.some((each) => each.kind === filed.kind && each.id === filed.id)) return [...news];
  return [...news, { client: filed.client, kind: filed.kind, id: filed.id, node: filed.node }];
}

/** What the notice says of `news`: the one thing, or how many from whom. */
export function noticeText(news: readonly AgentNews[], t: T): string {
  if (news.length === 0) return '';
  if (news.length === 1) {
    const [only] = news;
    return only.kind === 'proposal'
      ? t('agentNoticeProposal', { client: only.client, id: only.id })
      : t('agentNoticeFinding', { client: only.client, id: only.id, node: only.node });
  }
  const clients = new Set(news.map((each) => each.client));
  const client = clients.size === 1 ? news[0].client : t('agentNoticeAgents');
  return t('agentNoticeMany', { client, count: news.length });
}

/**
 * Where View goes: the latest proposal, since it is what waits on the user's
 * decision, else the latest finding.
 */
export function noticeTarget(news: readonly AgentNews[]): ReviewReveal | null {
  const proposal = [...news].reverse().find((each) => each.kind === 'proposal');
  const pick = proposal ?? news[news.length - 1];
  return pick ? { kind: pick.kind, id: pick.id } : null;
}
