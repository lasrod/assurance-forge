import { describe, expect, it } from 'vitest';
import { PROGRAM, SERVER_NAME, SETUP_CLIENTS, quoted, setupText } from './agentSetup';
import { setupClientName } from './AgentsDialog';
import type { AgentServer } from './core/Core';
import { MESSAGES } from './i18n/messages';

const windows: AgentServer = { path: String.raw`C:\Program Files\Assurance Forge\af-mcp.exe`, os: 'windows', found: true };
const macos: AgentServer = { path: "/Applications/Assurance Forge.app/Contents/MacOS/af-mcp", os: 'macos', found: true };
const linux: AgentServer = { path: '/usr/bin/af-mcp', os: 'linux', found: true };

describe('the setup of each client (milestone 5, step 4)', () => {
  it('registers af-mcp in Claude Code under the plugin’s name, the path quoted for the system', () => {
    expect(SERVER_NAME).toBe('assurance-forge');
    expect(setupText('claudeCode', windows)).toBe(
      String.raw`claude mcp add -s user assurance-forge -- "C:\Program Files\Assurance Forge\af-mcp.exe"`,
    );
    expect(setupText('claudeCode', macos)).toBe(
      "claude mcp add -s user assurance-forge -- '/Applications/Assurance Forge.app/Contents/MacOS/af-mcp'",
    );
    expect(setupText('claudeCode', linux)).toBe('claude mcp add -s user assurance-forge -- /usr/bin/af-mcp');
  });

  it('quotes only where it must, and a quote in a POSIX path as the shell reads it', () => {
    expect(quoted(String.raw`C:\tools\af-mcp.exe`, 'windows')).toBe(String.raw`C:\tools\af-mcp.exe`);
    expect(quoted(String.raw`C:\My tools\af-mcp.exe`, 'windows')).toBe(String.raw`"C:\My tools\af-mcp.exe"`);
    expect(quoted("/home/o'neil/af-mcp", 'linux')).toBe(String.raw`'/home/o'\''neil/af-mcp'`);
    expect(quoted('/home/$USER/af-mcp', 'macos')).toBe("'/home/$USER/af-mcp'");
  });

  it('gives Claude Desktop and VS Code their configuration as JSON, the path escaped as JSON escapes it', () => {
    expect(JSON.parse(setupText('claudeDesktop', windows))).toEqual({ mcpServers: { 'assurance-forge': { command: windows.path } } });
    expect(setupText('claudeDesktop', windows)).toContain(String.raw`"C:\\Program Files\\Assurance Forge\\af-mcp.exe"`);
    expect(JSON.parse(setupText('vscode', macos))).toEqual({
      mcpServers: { 'assurance-forge': { type: 'stdio', command: macos.path } },
    });
  });

  it('gives any other client the program itself', () => {
    expect(setupText('other', linux)).toBe('/usr/bin/af-mcp');
  });

  it('names the program, af-mcp, in the browser, which cannot know where it is', () => {
    expect(PROGRAM).toBe('af-mcp');
    expect(setupText('claudeCode', null)).toBe('claude mcp add -s user assurance-forge -- af-mcp');
    expect(JSON.parse(setupText('claudeDesktop', null))).toEqual({ mcpServers: { 'assurance-forge': { command: 'af-mcp' } } });
    expect(JSON.parse(setupText('vscode', null))).toEqual({ mcpServers: { 'assurance-forge': { type: 'stdio', command: 'af-mcp' } } });
    expect(setupText('other', null)).toBe('af-mcp');
  });

  it('names each client as its maker does, and any other in the interface language', () => {
    const t = (language: 'en' | 'ja') => (key: string) => MESSAGES[language][key as keyof (typeof MESSAGES)['ja']];
    expect(SETUP_CLIENTS.map((client) => setupClientName(client, t('en')))).toEqual([
      'Claude Code',
      'Claude Desktop',
      'VS Code',
      'Other MCP client',
    ]);
    expect(setupClientName('other', t('ja'))).toBe('その他の MCP クライアント');
  });
});
