// The setup of each client in View ▸ Agents (MCP)… (milestone 5, step 4;
// RA17): what the user runs or pastes so that their own agent starts
// af-mcp. In the desktop af-mcp is beside the application, and the shell
// says where; in the browser no page can know, so the setup names the
// program, `af-mcp`, as it is found on the user's PATH. What is shown is
// what Copy gives.

import type { AgentServer } from './core/Core';

/** The clients the dialog sets up, in its order. */
export type SetupClient = 'claudeCode' | 'claudeDesktop' | 'vscode' | 'other';

export const SETUP_CLIENTS: readonly SetupClient[] = ['claudeCode', 'claudeDesktop', 'vscode', 'other'];

/** The name af-mcp is registered under: the plugin's, so its agents find its tools. */
export const SERVER_NAME = 'assurance-forge';

/** The program, where the browser cannot know its path. */
export const PROGRAM = 'af-mcp';

/** The path as one word of a command line on `os`: quoted only where it must be. */
export function quoted(path: string, os: string | null): string {
  if (os === 'windows') return /^[A-Za-z0-9_\\/:.+-]+$/.test(path) ? path : `"${path}"`;
  return /^[A-Za-z0-9_/.+-]+$/.test(path) ? path : `'${path.replaceAll("'", `'\\''`)}'`;
}

/** What the user runs or pastes for `client`, with af-mcp at `server`'s path, or by name in the browser. */
export function setupText(client: SetupClient, server: AgentServer | null): string {
  const program = server?.path ?? PROGRAM;
  switch (client) {
    case 'claudeCode':
      return `claude mcp add -s user ${SERVER_NAME} -- ${quoted(program, server?.os ?? null)}`;
    case 'claudeDesktop':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { command: program } } }, null, 2);
    case 'vscode':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { type: 'stdio', command: program } } }, null, 2);
    case 'other':
      return program;
  }
}
