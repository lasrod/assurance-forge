// A stand-in for the shell of Assurance Forge Connect, for the browser tests
// (e2e/connect-app.spec.ts): only a build made with `--mode e2e` has it. The
// tools are the desktop's stand-in's (core/fakeAgents.ts); a test sets what
// they are before the page loads and reads what was asked.

import type { AgentServer } from '../core/Core';
import { fakeAgents } from '../core/fakeAgents';
import type { ConnectShell } from './shell';

declare global {
  interface Window {
    /** af-mcp as the shell finds it, set before the page loads. */
    __assuranceForgeConnectServer?: AgentServer | null;
    /** What the page had the shell open, in order, and `quit`. */
    __assuranceForgeConnectAsked?: string[];
    /** Opening anything fails. */
    __assuranceForgeConnectRefuse?: boolean;
  }
}

const HERE: AgentServer = { path: String.raw`C:\Users\you\AppData\Local\Assurance Forge Connect\af-mcp.exe`, os: 'windows', found: true, bundle: 'https://example.org/bundle.mcpb', plugin: null, temporary: null };

export function fakeShell(): ConnectShell {
  const tools = fakeAgents().tools;
  if (!tools) throw new Error('the stand-in has no tools');
  const asked = (what: string) => {
    (window.__assuranceForgeConnectAsked ??= []).push(what);
    return window.__assuranceForgeConnectRefuse ? Promise.reject(new Error('agent-file-unopened')) : Promise.resolve();
  };
  return {
    version: () => Promise.resolve('0.7.0'),
    server: () => Promise.resolve(window.__assuranceForgeConnectServer === undefined ? HERE : window.__assuranceForgeConnectServer),
    tools,
    openFile: (which) => asked(which),
    openWebApplication: () => asked('web'),
    quit: () => void asked('quit'),
  };
}
