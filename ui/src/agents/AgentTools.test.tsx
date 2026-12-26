// @vitest-environment happy-dom
//
// What a change of Claude Code's settings came to, said beside its tool where
// the settings do not read afterwards (#1742): neither that it was done nor
// that it was not, and where the old entry is, if one was kept.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, expect, it } from 'vitest';
import { AgentToolList } from './AgentTools';
import type { AgentServer, AgentTool } from '../core/Core';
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

const COPY = '/home/u/.claude.json.before-assurance-forge-1';
const tool = (more: string[]): AgentTool =>
  ({ tool: 'claudeCode', state: 'connected', args: [], settings: '/home/u/.claude.json', copy: COPY, runs: '/opt/af-mcp', entry: 'e1', more }) as AgentTool;

async function shown(more: string[], code: string, language: Language) {
  const asked: string[] = [];
  const refuse = async (which: string) => {
    asked.push(which);
    throw code;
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

it.each([
  ['en', 'it is not known whether the change was made'],
  ['ja', '変更されたかどうかは不明です'],
] as const)('settings that do not read afterwards are said so, in %s, with the copy only where there is one', async (language, words) => {
  const without = await shown([], 'agent-tool-unread', language);
  expect(without.asked).toEqual(['claudeCode']);
  expect(without.came()).toContain(words);
  expect(without.came()).not.toContain(COPY);
});

it.each(['en', 'ja'] as const)('an address beside the program is asked about first, and the copy named, in %s', async (language) => {
  const kept = await shown(['url'], 'agent-tool-unread-kept', language);
  expect(kept.asked).toEqual([]);
  expect(document.querySelector('[data-testid="agent-tool-more"]')!.textContent).toContain('url');
  await kept.press('agent-tool-confirm');
  expect(kept.asked).toEqual(['claudeCode']);
  expect(kept.came()).toContain(COPY);
});
