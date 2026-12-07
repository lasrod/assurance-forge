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

/** A Windows shell, where a command line must be written for the one it is pasted into (DI12). */
export type WindowsShell = 'powershell' | 'cmd';

/** One form of a client's setup: its text, and the shell it is for where Windows needs one per shell. */
export interface SetupForm {
  text: string;
  shell?: WindowsShell;
}

/**
 * What PowerShell reads inside double quotes: a variable (`$`), an escape
 * (the backtick), and the typographic double quotes it takes for `"`.
 */
const POWERSHELL_READS = /[$`“”„]/;
/** The quotes PowerShell takes for `'`, each doubled inside single quotes. */
const POWERSHELL_SINGLE = /['‘’‚‛]/g;

/** The path as one word of a command line on `os`: quoted only where it must be. */
export function quoted(path: string, os: string | null): string {
  if (os === 'windows') return /^[A-Za-z0-9_\\/:.+-]+$/.test(path) ? path : `"${path}"`;
  return /^[A-Za-z0-9_/.+-]+$/.test(path) ? path : `'${path.replaceAll("'", `'\\''`)}'`;
}

/**
 * A Windows path as one word for PowerShell: in single quotes, where
 * nothing is expanded, once it has a character PowerShell reads inside
 * double quotes; as `quoted` otherwise.
 */
export function powershellWord(path: string): string {
  if (!POWERSHELL_READS.test(path)) return quoted(path, 'windows');
  return `'${path.replace(POWERSHELL_SINGLE, (quote) => quote + quote)}'`;
}

/**
 * A Windows path as one word for cmd, which expands `%NAME%` even inside
 * double quotes. Each `%` is written outside the quotes as `^%`: cmd then
 * finds no variable whose name starts with a quote and ends with a caret,
 * leaves the text as it is, and takes the caret away. A part's backslashes
 * before a closing quote are put after it, where a program reads them as
 * backslashes, not as an escaped quote.
 */
export function cmdWord(path: string): string {
  if (!path.includes('%')) return quoted(path, 'windows');
  return path
    .split('%')
    .map((part) => {
      const backslashes = /\\*$/.exec(part)?.[0] ?? '';
      const inside = part.slice(0, part.length - backslashes.length);
      return (inside === '' ? '' : `"${inside}"`) + backslashes;
    })
    .join('^%');
}

/** What the user runs or pastes for `client`, with af-mcp at `server`'s path, or by name in the browser. */
export function setupText(client: SetupClient, server: AgentServer | null): string {
  const program = server?.path ?? PROGRAM;
  switch (client) {
    case 'claudeCode':
      return command(quoted(program, server?.os ?? null));
    case 'claudeDesktop':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { command: program } } }, null, 2);
    case 'vscode':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { type: 'stdio', command: program } } }, null, 2);
    case 'other':
      return program;
  }
}

function command(word: string): string {
  return `claude mcp add -s user ${SERVER_NAME} -- ${word}`;
}

/**
 * The forms of `client`'s setup the dialog shows, each with its Copy: one,
 * but for Claude Code on Windows where af-mcp's path has a character
 * PowerShell or cmd would expand, which has one for each (DI12). None where
 * the application runs from a place that does not last, whose path is not
 * one to copy (DI10).
 */
export function setupForms(client: SetupClient, server: AgentServer | null): SetupForm[] {
  if (server?.temporary) return [];
  if (client === 'claudeCode' && server?.os === 'windows') {
    const powershell = powershellWord(server.path);
    const cmd = cmdWord(server.path);
    if (powershell !== cmd) {
      return [
        { text: command(powershell), shell: 'powershell' },
        { text: command(cmd), shell: 'cmd' },
      ];
    }
  }
  return [{ text: setupText(client, server) }];
}
