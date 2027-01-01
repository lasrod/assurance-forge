// The page of Assurance Forge Connect (crates/af-connect-app, #1621), a
// build of its own (vite.connect.config.ts). The commands are the desktop
// application's, by the same names.

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { getVersion } from '@tauri-apps/api/app';
import { invoke, isTauri } from '@tauri-apps/api/core';
import type { AgentServer, AgentTool } from '../core/Core';
import { IconLine } from '../design';
import { initialLanguage } from '../i18n/messages';
import { ConnectApp } from './ConnectApp';
import type { ConnectShell } from './shell';
import '../app.css';
import './connect.css';

const shell: ConnectShell = {
  version: getVersion,
  server: () => invoke<AgentServer | null>('agents_server'),
  tools: {
    look: () => invoke<AgentTool[]>('agent_tools'),
    connect: (tool, seen) => invoke('connect_agent_tool', { tool, seen }),
    disconnect: (tool, seen) => invoke('disconnect_agent_tool', { tool, seen }),
  },
  openFile: (which) => invoke('open_agent_file', { which }),
  openWebApplication: () => invoke('open_web_application'),
  quit: () => void invoke('quit'),
};

/** The shell; in the browser tests' build alone, one stood in for (`fakeShell.ts`). */
async function shellHere(): Promise<ConnectShell> {
  if (import.meta.env.MODE === 'e2e' && !isTauri()) return (await import('./fakeShell')).fakeShell();
  return shell;
}

const root = document.getElementById('root');
const language = initialLanguage(location.search, navigator.languages);
document.documentElement.lang = language;
if (root) {
  void shellHere().then((here) =>
    createRoot(root).render(
      <StrictMode>
        <IconLine>
          <ConnectApp shell={here} language={language} />
        </IconLine>
      </StrictMode>,
    ),
  );
}
