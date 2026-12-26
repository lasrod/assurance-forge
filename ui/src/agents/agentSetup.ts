// The setup of each client in View ▸ Agents (MCP)… (milestone 5, step 4;
// RA17; step 1 of docs/roadmap/agent-clients.md, #1321): what the user runs
// or pastes so that their own agent starts af-mcp, and for a client that
// has one, the link that installs it there. In the desktop af-mcp is beside
// the application, and the shell says where; in the browser no page can
// know, so the setup names the program, `af-mcp`, as it is found on the
// user's PATH. What is shown is what Copy gives.
//
// Each client's form, as its maker documents it (read 16 December 2026):
// - Claude Code: `claude mcp add`, https://code.claude.com/docs/en/mcp
// - Codex: `codex mcp add <name> -- <command>`, written to ~/.codex/config.toml,
//   https://learn.chatgpt.com/docs/extend/mcp?surface=cli
// - VS Code: `mcpServers` with `type` and `command`, the portable Copilot form,
//   https://code.visualstudio.com/docs/agents/reference/mcp-configuration; its
//   install link `vscode:mcp/install?<JSON, URI-encoded>` with `name` and
//   `command`, https://code.visualstudio.com/api/extension-guides/ai/mcp
// - Cursor: `mcpServers` in ~/.cursor/mcp.json, with `type` and `command`,
//   https://docs.grok.com/build/agents-window/mcp; its install link
//   `cursor://anysphere.cursor-deeplink/mcp/install?name=<name>&config=<base64 of
//   the JSON>`, https://docs.grok.com/build/agents-window/mcp/install-links
// - Gemini CLI: `gemini mcp add [options] <name> <command>`, `-s user` for
//   ~/.gemini/settings.json, https://geminicli.com/docs/tools/mcp-server/

import type { AgentServer } from '../core/Core';
import type { BuildInfo } from '../shell/build';

/** The clients the dialog sets up, in its order: those fully supported first (AC1), then those on a best effort. */
export type SetupClient = 'claudeCode' | 'claudeDesktop' | 'codex' | 'vscode' | 'cursor' | 'gemini' | 'other';

export const SETUP_CLIENTS: readonly SetupClient[] = ['claudeCode', 'claudeDesktop', 'codex', 'vscode', 'cursor', 'gemini', 'other'];

/** The clients with a link that installs af-mcp in them; the desktop's shell builds the same link from its own path. */
export type InstallClient = 'vscode' | 'cursor';

/** Where the releases are, each with af-mcp for each system and processor (#1321). */
export const RELEASES = 'https://github.com/lasrod/assurance-forge/releases';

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
const POWERSHELL_READS = /[$`“”\u201E]/;
/** The quotes PowerShell takes for `'`, each doubled inside single quotes. */
const POWERSHELL_SINGLE = /['‘’\u201A\u201B]/g;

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

/** A client set up by a command line: one form per Windows shell where the path needs it (DI12). */
type CommandClient = 'claudeCode' | 'codex' | 'gemini';

function isCommand(client: SetupClient): client is CommandClient {
  return client === 'claudeCode' || client === 'codex' || client === 'gemini';
}

/** What the user runs or pastes for `client`, with af-mcp at `server`'s path, or by name in the browser. */
export function setupText(client: SetupClient, server: AgentServer | null): string {
  const program = server?.path ?? PROGRAM;
  if (isCommand(client)) return command(client, quoted(program, server?.os ?? null));
  switch (client) {
    case 'claudeDesktop':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { command: program } } }, null, 2);
    case 'vscode':
    case 'cursor':
      return JSON.stringify({ mcpServers: { [SERVER_NAME]: { type: 'stdio', command: program } } }, null, 2);
    case 'other':
      return program;
  }
}

function command(client: CommandClient, word: string): string {
  switch (client) {
    case 'claudeCode':
      return `claude mcp add -s user ${SERVER_NAME} -- ${word}`;
    case 'codex':
      return `codex mcp add ${SERVER_NAME} -- ${word}`;
    case 'gemini':
      return `gemini mcp add -s user ${SERVER_NAME} ${word}`;
  }
}

/** `text` as encodeURIComponent writes it; the desktop's shell writes the same (af-connect, setup.rs). */
function uriComponent(text: string): string {
  return encodeURIComponent(text);
}

/** `text`'s UTF-8 in base64 with padding, which `btoa` alone cannot do past Latin-1. */
function base64(text: string): string {
  let binary = '';
  for (const byte of new TextEncoder().encode(text)) binary += String.fromCharCode(byte);
  return btoa(binary);
}

/**
 * The link that installs af-mcp in `client`, carrying only its name and
 * af-mcp's path (by name in the browser); null where there is no path to
 * give: af-mcp is not beside the desktop application, or its place does not
 * last (DI10). The desktop's shell opens the same link, which it builds
 * from its own path (`open_agent_file`); the browser follows it as a link.
 * Nothing leaves the machine: the system hands it to the client.
 */
export function installLink(client: InstallClient, server: AgentServer | null): string | null {
  if (server && (!server.found || server.temporary)) return null;
  const program = server?.path ?? PROGRAM;
  switch (client) {
    case 'vscode':
      return `vscode:mcp/install?${uriComponent(JSON.stringify({ name: SERVER_NAME, command: program }))}`;
    case 'cursor':
      return `cursor://anysphere.cursor-deeplink/mcp/install?name=${uriComponent(SERVER_NAME)}&config=${uriComponent(base64(JSON.stringify({ command: program })))}`;
  }
}

/** Whether `client` has an install link. */
export function isInstallClient(client: SetupClient): client is InstallClient {
  return client === 'vscode' || client === 'cursor';
}

/** The release af-mcp comes from: the one the build is stamped with; else the list of releases, the latest first. */
export function releaseAddress(build: Pick<BuildInfo, 'agents'>): string {
  return build.agents ? `${RELEASES}/tag/${encodeURIComponent(build.agents)}` : RELEASES;
}

/** The systems a release has af-mcp for, each for one processor. */
export type AgentSystem = 'windows' | 'macos' | 'linux';

export const AGENT_SYSTEMS: readonly AgentSystem[] = ['windows', 'macos', 'linux'];

/** What a release calls each system and its processor; Windows on Arm runs the x64 program. */
const SYSTEM_FILES: Record<AgentSystem, string> = { windows: 'windows-x86_64', macos: 'macos-aarch64', linux: 'linux-x86_64' };

/** What the browser downloads from a release (#1465): Assurance Forge Connect (#1621), the bundle Claude Desktop opens, or af-mcp alone. */
export type AgentDownload = 'connect' | 'bundle' | 'program';

/** Connect's installer on each system, after the system's name. */
const CONNECT_FILES: Record<AgentSystem, string> = { windows: '-connect-setup.exe', macos: '-connect.dmg', linux: '-connect.deb' };

/** Whether the release `tag` has Assurance Forge Connect: 0.7.0 is the first (`hasConnect`, deploy/web/site.mjs). */
function hasConnect(tag: string): boolean {
  const [, major, minor] = /^(\d+)\.(\d+)\./.exec(tag) ?? [];
  return Number(major) > 0 || Number(minor) >= 7;
}

/**
 * The address of `kind` for `system` in the release `release`, as the
 * Release workflow names its files; null without a release, for the
 * bundle on Linux, which has no Claude Desktop, and for Connect in a
 * release before it. deploy/web/site.mjs stamps
 * the daily build with a release only if it has each of these.
 */
export function agentFile(kind: AgentDownload, system: AgentSystem, release: string): string | null {
  if (!release || (kind === 'bundle' && system === 'linux') || (kind === 'connect' && !hasConnect(release))) return null;
  const end = kind === 'connect' ? CONNECT_FILES[system] : kind === 'bundle' ? '.mcpb' : system === 'windows' ? '-af-mcp.exe' : '-af-mcp';
  const tag = encodeURIComponent(release);
  return `${RELEASES}/download/${tag}/assurance-forge-${tag}-${SYSTEM_FILES[system]}${end}`;
}

/**
 * The system the browser says it runs on, by its platform (`Win32`,
 * `MacIntel`, `Linux x86_64`, or `Windows`, `macOS`, `Linux`); null for any
 * other, a phone's among them, whose Linux is Arm's.
 */
export function agentSystem(platform: string): AgentSystem | null {
  if (/^win/i.test(platform)) return 'windows';
  if (/^mac/i.test(platform)) return 'macos';
  if (/^linux(?!.*(arm|aarch))/i.test(platform)) return 'linux';
  return null;
}

/** This browser's platform, by the newer interface where it has it. */
export function browserPlatform(): string {
  const { userAgentData } = navigator as Navigator & { userAgentData?: { platform?: string } };
  return userAgentData?.platform || navigator.platform;
}

/**
 * The forms of `client`'s setup the dialog shows, each with its Copy: one,
 * but for a command line (Claude Code, Codex, Gemini CLI) on Windows where
 * af-mcp's path has a character PowerShell or cmd would expand, which has
 * one for each (DI12). None where the application runs from a place that
 * does not last, whose path is not one to copy (DI10).
 */
export function setupForms(client: SetupClient, server: AgentServer | null): SetupForm[] {
  if (server?.temporary) return [];
  if (isCommand(client) && server?.os === 'windows') {
    const powershell = powershellWord(server.path);
    const cmd = cmdWord(server.path);
    if (powershell !== cmd) {
      return [
        { text: command(client, powershell), shell: 'powershell' },
        { text: command(client, cmd), shell: 'cmd' },
      ];
    }
  }
  return [{ text: setupText(client, server) }];
}
