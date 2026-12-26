// @vitest-environment happy-dom
//
// What a change of Claude Code's settings came to, said beside its tool where
// it was not done (#1742): what is known and no more, and where the copy the
// shell made is, not the one the question foresaw.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { AgentToolList } from './AgentTools';
import type { AgentServer, AgentTool, AgentToolRefusal } from '../core/Core';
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
const tool = (more: string[]): AgentTool =>
  ({ tool: 'claudeCode', state: 'connected', args: [], settings: '/home/u/.claude.json', copy: FORESEEN, runs: '/opt/af-mcp', entry: 'e1', more }) as AgentTool;

async function shown(more: string[], refusal: AgentToolRefusal | string, language: Language) {
  const asked: string[] = [];
  const refuse = async (which: string) => {
    asked.push(which);
    throw refusal;
  };
  await act(async () =>
    root.render(
      <AgentToolList
        tools={{ look: async () => [tool(more)], connect: refuse, disconnect: refuse } as never}
        server={{ bundle: false } as unknown as AgentServer}
        t={(key, values) => translate(language, key, values)}
        onTools={() => undefined}
        onOpenFile={() => undefined}
        onByHand={() => undefined}
      />,
    ),
  );
  const press = (testId: string) => act(async () => document.querySelector<HTMLButtonElement>(`[data-testid="${testId}"]`)!.click());
  await press('agent-tool-act');
  return { asked, press, came: () => document.querySelector('[data-testid="agent-tool-came"]')!.textContent };
}

const UNKNOWN = { en: 'it is not known whether the change was made', ja: '変更されたかどうかは不明です' };
const OTHER = { en: 'It was left as it is.', ja: 'そのサーバーは変更していません。' };
const LOST = { en: 'the new one could not be added', ja: '新しいサーバーを追加できませんでした' };
const OVER = { en: 'wrote its own settings over the change', ja: '自身の設定で変更を上書きしました' };
const COPIED = { en: ` ${MADE}.`, ja: ` ${MADE} ` };

const CODES = { 'agent-tool-unread': UNKNOWN, 'agent-tool-other': OTHER, 'agent-tool-not-kept': OVER, 'agent-tool-lost': LOST };
const cases = (['en', 'ja'] as const).flatMap((language) => Object.entries(CODES).map(([code, words]) => ({ language, code, words })));

it.each(cases)('$code says that alone, and the copy that was made, in $language', async ({ language, code, words }) => {
  const kept = await shown(['url'], { code, copy: MADE }, language);
  // An address beside the program goes with it: asked about first.
  expect(kept.asked).toEqual([]);
  expect(document.querySelector('[data-testid="agent-tool-more"]')!.textContent).toContain('url');
  await kept.press('agent-tool-confirm');
  expect(kept.asked).toEqual(['claudeCode']);
  expect(kept.came()).toContain(COPIED[language]);
  expect(kept.came()).not.toContain(FORESEEN);
  for (const other of Object.values(CODES)) expect(kept.came()!.includes(other[language])).toBe(other === words);
});

it.each(cases.filter(({ code }) => code !== 'agent-tool-lost'))('$code names no copy where none was made, in $language', async ({ language, code, words }) => {
  const without = await shown([], { code, copy: null }, language);
  expect(without.asked).toEqual(['claudeCode']);
  expect(without.came()).toContain(words[language]);
  expect(without.came()).not.toContain('before-assurance-forge');
});

it('a command that failed otherwise is said not to be done', async () => {
  expect((await shown([], 'core-poisoned', 'en')).came()).toBe('Not done. Try again.');
});
