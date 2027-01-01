// @vitest-environment happy-dom
//
// What a change of Claude Code's settings came to, said beside its tool
// (#1742): what is known and no more, and where the copy the shell made is,
// not the one the question foresaw.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { AgentToolList } from './AgentTools';
import type { AgentTool, AgentToolDone, AgentToolRefusal } from '../core/Core';
import { translate, type Language } from '../i18n/messages';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;
beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

/** The copy the question names, and the one then made. */
const FORESEEN = '/home/u/.claude.json.before-assurance-forge-1';
const MADE = '/home/u/.claude.json.before-assurance-forge-2';
const base = { tool: 'claudeCode', settings: '/home/u/.claude.json', copy: FORESEEN, runs: '/opt/af-mcp', entry: 'e1' } as const;
/** Ours, with a key: disconnected once asked about. */
const OURS: AgentTool = { ...base, state: 'connected', args: [], more: ['env'] };
/** Ours as Connect writes it: disconnected with no question and no copy. */
const PLAIN: AgentTool = { ...base, copy: null, state: 'connected', args: [], more: [] };
/** An older server: replaced. */
const OLDER: AgentTool = { ...base, state: 'other', command: 'old', more: ['url'] };

/** The list, its one action pressed and the question answered; what it asked of the shell, which answers `came`. */
async function acted(tool: AgentTool, came: AgentToolDone | { refused: AgentToolRefusal | string }, language: Language) {
  const asked: string[] = [];
  const answer = (what: string) => async (which: string, seen: string | null) => {
    asked.push(`${what} ${which} ${seen}`);
    if ('refused' in came) throw came.refused;
    return came;
  };
  await act(async () =>
    root.render(
      <AgentToolList
        tools={{ look: async () => [tool], connect: answer('connect'), disconnect: answer('disconnect') }}
        server={{ path: '/opt/af-mcp', os: 'linux', found: true }}
        t={(key, values) => translate(language, key, values)}
        onTools={() => undefined}
        onOpenFile={() => undefined}
        onByHand={() => undefined}
      />,
    ),
  );
  const press = (testId: string) => act(async () => document.querySelector<HTMLButtonElement>(`[data-testid="${testId}"]`)!.click());
  await press('agent-tool-act');
  const question = document.querySelector('[data-testid="agent-tool-plan"]')?.textContent ?? null;
  if (question !== null) {
    expect(asked).toEqual([]);
    await press('agent-tool-confirm');
  }
  return { asked, question, said: document.querySelector('[data-testid="agent-tool-came"]')!.textContent! };
}

const UNKNOWN = { en: 'could not be read afterwards', ja: 'の設定を読み取れなかったため' };
const RUNNING = { en: 'may still be running', ja: 'まだ実行中の可能性' };
const OTHER = { en: 'It was left as it is.', ja: 'そのサーバーは変更していません。' };
const LOST = { en: 'the new one could not be added', ja: '新しいサーバーを追加できませんでした' };
const GONE = { en: 'settings no longer hold the change', ja: '設定に変更が残っていません' };
const COPIED = { en: ` ${MADE}.`, ja: ` ${MADE} ` };

const CODES = { 'agent-tool-unread': UNKNOWN, 'agent-tool-running': RUNNING, 'agent-tool-other': OTHER, 'agent-tool-not-kept': GONE, 'agent-tool-lost': LOST };
const LANGUAGES = ['en', 'ja'] as const;
const cases = LANGUAGES.flatMap((language) => Object.entries(CODES).map(([code, words]) => ({ language, code, words })));
const alone = (said: string, words: (typeof CODES)[keyof typeof CODES], language: Language) => {
  for (const each of Object.values(CODES)) expect(said.includes(each[language])).toBe(each === words);
};

it.each(cases)('replacing, $code says that alone, and the copy that was made, in $language', async ({ language, code, words }) => {
  const { asked, question, said } = await acted(OLDER, { refused: { code, copy: MADE } }, language);
  expect(asked).toEqual(['connect claudeCode e1']);
  // What goes with it by name, and the copy foreseen.
  expect(question).toContain('url');
  expect(question).toContain(FORESEEN);
  expect(said).toContain(COPIED[language]);
  expect(said).not.toContain(FORESEEN);
  // Kept on purpose, not one that could not be deleted.
  expect(said).not.toContain({ en: 'could not be deleted', ja: '削除できませんでした' }[language]);
  alone(said, words, language);
});

// Lost is only ever said of a server that was to be replaced.
const leaving = cases.filter(({ code }) => code !== 'agent-tool-lost');
it.each(leaving)('disconnecting, $code names the copy where one was made and none else, in $language', async ({ language, code, words }) => {
  const kept = await acted(OURS, { refused: { code, copy: MADE } }, language);
  expect(kept.asked).toEqual(['disconnect claudeCode e1']);
  // Asked about first, with what goes with it.
  expect(kept.question).toContain('env');
  expect(kept.said).toContain(COPIED[language]);
  alone(kept.said, words, language);
  const none = await acted(PLAIN, { refused: { code, copy: null } }, language);
  expect(none.asked).toEqual(['disconnect claudeCode e1']);
  expect(none.question).toBeNull();
  expect(none.said).not.toContain('before-assurance-forge');
  alone(none.said, words, language);
});

it.each(LANGUAGES)('done, the copy is named where it is another than the one shown, in %s', async (language) => {
  for (const tool of [OLDER, OURS]) {
    const as = await acted(tool, { copy: FORESEEN }, language);
    expect(as.said).not.toContain('before-assurance-forge');
    const another = await acted(tool, { copy: MADE }, language);
    expect(another.said).toContain(as.said);
    expect(another.said).toContain(COPIED[language]);
  }
});

// #1764: nothing came of it, and the copy made for it could not be deleted.
it.each(LANGUAGES)('a copy that could not be deleted is told of, in %s', async (language) => {
  for (const code of ['agent-tool-changed', 'agent-tool-unwritten', 'agent-tool-command', 'agent-tool-unreadable']) {
    const none = await acted(OLDER, { refused: { code, copy: null } }, language);
    expect(none.said).not.toContain('before-assurance-forge');
    const left = await acted(OLDER, { refused: { code, copy: MADE } }, language);
    expect(left.said).toContain(none.said);
    expect(left.said).toContain(MADE);
    expect(left.said).toContain({ en: 'could not be deleted', ja: '削除できませんでした' }[language]);
  }
});

// #1764: written in part, it is no copy of what was there.
it.each(LANGUAGES)('a part of a copy that could not be deleted is not called a copy of what was there, in %s', async (language) => {
  const { said } = await acted(OLDER, { refused: { code: 'agent-tool-part', copy: MADE } }, language);
  expect(said).toContain(MADE);
  expect(said).toContain({ en: 'A part of the copy could not be deleted', ja: '不完全なコピー' }[language]);
  expect(said).toContain({ en: 'It may hold keys.', ja: 'キーが含まれている可能性' }[language]);
  expect(said).not.toContain({ en: 'A copy with what was there', ja: '元の内容' }[language]);
});

it('no copy is promised where none is made', async () => {
  const beside: AgentTool = { ...base, copy: null, state: 'package', version: null, older: false, also: '/opt/af-mcp', more: [] };
  const { asked, question } = await acted(beside, { copy: null }, 'en');
  expect(asked).toEqual(['connect claudeCode e1']);
  expect(question).not.toContain('Copy kept');
});

it('a command that failed otherwise is said not to be done', async () => {
  expect((await acted(PLAIN, { refused: 'core-poisoned' }, 'en')).said).toBe('Not done. Try again.');
});
