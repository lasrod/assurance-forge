import { describe, expect, it } from 'vitest';
import { noticeTarget, noticeText, withNews, type AgentNews } from './agentNotice';
import { translate, type MessageKey } from './i18n/messages';

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);

describe('withNews', () => {
  it('adds a finding or a proposal once, and never a mark', () => {
    let news: AgentNews[] = [];
    news = withNews(news, { client: 'Claude Code', kind: 'proposal', id: 'P1', node: '' });
    news = withNews(news, { client: 'Claude Code', kind: 'proposal', id: 'P1', node: '' });
    news = withNews(news, { client: 'Claude Code', kind: 'mark', id: null, node: 'Goal G2' });
    news = withNews(news, { client: 'Claude Code', kind: 'finding', id: 'F1', node: 'Goal G2' });
    expect(news.map((each) => each.id)).toEqual(['P1', 'F1']);
  });
});

describe('noticeText', () => {
  it('names the one thing filed and asks', () => {
    expect(noticeText([{ client: 'Claude Code', kind: 'proposal', id: 'P1', node: '' }], t)).toBe(
      'Claude Code proposed P1 for you to review. View it now?',
    );
    expect(noticeText([{ client: 'Claude Code', kind: 'finding', id: 'F3', node: 'Goal G2' }], t)).toBe('Claude Code filed F3 on Goal G2. View it now?');
  });

  it('counts several, and names the client only when there is one', () => {
    const news: AgentNews[] = [
      { client: 'Claude Code', kind: 'finding', id: 'F1', node: 'Goal G2' },
      { client: 'Claude Code', kind: 'proposal', id: 'P1', node: '' },
    ];
    expect(noticeText(news, t)).toBe('Claude Code filed 2 new items in the review. View them now?');
    expect(noticeText([...news, { client: 'Claude Desktop', kind: 'finding', id: 'F2', node: 'Goal G3' }], t)).toBe(
      'Agents filed 3 new items in the review. View them now?',
    );
  });
});

describe('noticeTarget', () => {
  it('goes to the latest proposal, else the latest finding', () => {
    expect(noticeTarget([])).toBeNull();
    expect(
      noticeTarget([
        { client: 'a', kind: 'proposal', id: 'P1', node: '' },
        { client: 'a', kind: 'proposal', id: 'P2', node: '' },
        { client: 'a', kind: 'finding', id: 'F9', node: 'x' },
      ]),
    ).toEqual({ kind: 'proposal', id: 'P2' });
    expect(
      noticeTarget([
        { client: 'a', kind: 'finding', id: 'F1', node: 'x' },
        { client: 'a', kind: 'finding', id: 'F2', node: 'x' },
      ]),
    ).toEqual({ kind: 'finding', id: 'F2' });
  });
});
