import { describe, expect, it } from 'vitest';
import type { Review } from '../core/Core';
import { noticeTarget, noticeText, unsettledNews, waitingNews, withNews, type AgentNews } from './agentNotice';
import { translate, type Language, type MessageKey } from '../i18n/messages';

const words = (language: Language) => (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
const t = words('en');
const names = { client: (client: string) => client || 'an agent with no name', node: (id: string) => `Goal ${id}` };

describe('withNews', () => {
  it('adds a finding or a proposal once, and never a mark', () => {
    let news: AgentNews[] = [];
    news = withNews(news, { client: 'Claude Code', kind: 'proposal', id: 'P1', node: null });
    news = withNews(news, { client: 'Claude Code', kind: 'proposal', id: 'P1', node: null });
    news = withNews(news, { client: 'Claude Code', kind: 'mark', id: null, node: 'G2' });
    news = withNews(news, { client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G2' });
    expect(news.map((each) => each.id)).toEqual(['P1', 'F1']);
  });
});

describe('waitingNews', () => {
  const review = {
    findings: [
      { id: 'F1', status: { status: 'open' } },
      { id: 'F2', status: { status: 'resolved' } },
    ],
    proposals: [
      { id: 'P1', status: { status: 'open' } },
      { id: 'P2', status: { status: 'accepted' } },
    ],
  } as unknown as Review;
  const news: AgentNews[] = [
    { client: 'a', kind: 'finding', id: 'F1', node: 'G2' },
    { client: 'a', kind: 'finding', id: 'F2', node: 'G2' },
    { client: 'a', kind: 'proposal', id: 'P1', node: null },
    { client: 'a', kind: 'proposal', id: 'P2', node: null },
    { client: 'a', kind: 'proposal', id: 'P3', node: null },
  ];

  it('keeps what the review holds and still waits on the user', () => {
    // F2 resolved and P2 accepted by the user meanwhile; P3 not read yet.
    expect(waitingNews(news, review).map((each) => each.id)).toEqual(['F1', 'P1']);
    expect(waitingNews(news, null)).toEqual([]);
  });
});

describe('unsettledNews', () => {
  it('drops what the review holds and no longer waits on the user, and keeps what it has not read yet', () => {
    const review = {
      findings: [
        { id: 'F1', status: { status: 'open' } },
        { id: 'F2', status: { status: 'resolved' } },
      ],
      proposals: [{ id: 'P1', status: { status: 'rejected' } }],
    } as unknown as Review;
    const news: AgentNews[] = [
      { client: 'a', kind: 'finding', id: 'F1', node: 'G2' },
      { client: 'a', kind: 'finding', id: 'F2', node: 'G2' },
      { client: 'a', kind: 'proposal', id: 'P1', node: null },
      { client: 'a', kind: 'proposal', id: 'P2', node: null },
    ];
    expect(unsettledNews(news, review).map((each) => each.id)).toEqual(['F1', 'P2']);
  });
});

describe('noticeText', () => {
  it('names the one thing filed and asks', () => {
    expect(noticeText([{ client: 'Claude Code', kind: 'proposal', id: 'P1', node: null }], t, names)).toBe(
      'Claude Code proposed P1 for you to review. View it now?',
    );
    expect(noticeText([{ client: 'Claude Code', kind: 'finding', id: 'F3', node: 'G2' }], t, names)).toBe('Claude Code filed F3 on Goal G2. View it now?');
  });

  it('counts several, and names the client only when there is one', () => {
    const news: AgentNews[] = [
      { client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G2' },
      { client: 'Claude Code', kind: 'proposal', id: 'P1', node: null },
    ];
    expect(noticeText(news, t, names)).toBe('Claude Code filed 2 new items in the review. View them now?');
    expect(noticeText([...news, { client: 'Claude Desktop', kind: 'finding', id: 'F2', node: 'G3' }], t, names)).toBe(
      'Agents filed 3 new items in the review. View them now?',
    );
  });

  it('words the client and the node when shown, in the language shown then', () => {
    const japanese = { client: (client: string) => client || '名前のないエージェント', node: (id: string) => `ゴール ${id}` };
    expect(noticeText([{ client: '', kind: 'finding', id: 'F1', node: 'G2' }], words('ja'), japanese)).toBe(
      '名前のないエージェント が ゴール G2 に F1 を記録しました。今すぐ表示しますか？',
    );
  });
});

describe('noticeTarget', () => {
  it('goes to the latest proposal, else the latest finding, and selects its node', () => {
    expect(noticeTarget([])).toBeNull();
    expect(
      noticeTarget([
        { client: 'a', kind: 'proposal', id: 'P1', node: null },
        { client: 'a', kind: 'proposal', id: 'P2', node: null },
        { client: 'a', kind: 'finding', id: 'F9', node: 'x' },
      ]),
    ).toEqual({ kind: 'proposal', id: 'P2', select: true, filter: 'agents' });
    expect(
      noticeTarget([
        { client: 'a', kind: 'finding', id: 'F1', node: 'x' },
        { client: 'a', kind: 'finding', id: 'F2', node: 'x' },
      ]),
    ).toEqual({ kind: 'finding', id: 'F2', select: true, filter: 'agents' });
    expect(noticeTarget([{ client: 'a', kind: 'finding', id: 'F1', node: 'x' }])).toEqual({ kind: 'finding', id: 'F1', select: true });
  });
});
