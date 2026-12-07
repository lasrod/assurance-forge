import { describe, expect, it } from 'vitest';
import { PROGRAM, SERVER_NAME, SETUP_CLIENTS, cmdWord, powershellWord, quoted, setupForms, setupText } from './agentSetup';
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

  // DI12: inside double quotes PowerShell expands `$name` and the backtick's
  // escapes, and cmd expands `%name%`, so a path with them would name
  // another program. Each shell gets a form it reads as written.
  it('gives Claude Code on Windows a form per shell where PowerShell or cmd would expand the path', () => {
    const at = (path: string): AgentServer => ({ path, os: 'windows', found: true });
    // A path neither expands: one form, read alike by both.
    expect(setupForms('claudeCode', windows)).toEqual([{ text: setupText('claudeCode', windows) }]);

    const dollar = String.raw`C:\Users\a$b\Assurance Forge\af-mcp.exe`;
    expect(setupForms('claudeCode', at(dollar))).toEqual([
      { text: String.raw`claude mcp add -s user assurance-forge -- 'C:\Users\a$b\Assurance Forge\af-mcp.exe'`, shell: 'powershell' },
      // cmd reads `$` as itself.
      { text: String.raw`claude mcp add -s user assurance-forge -- "C:\Users\a$b\Assurance Forge\af-mcp.exe"`, shell: 'cmd' },
    ]);

    expect(powershellWord(String.raw`C:\it` + '`s\\af-mcp.exe')).toBe(String.raw`'C:\it` + '`s\\af-mcp.exe\'');
    // A quote PowerShell takes for `'` is doubled, the typographic ones too.
    expect(powershellWord(String.raw`C:\O'Neil $x\af-mcp.exe`)).toBe(String.raw`'C:\O''Neil $x\af-mcp.exe'`);
    expect(powershellWord('C:\\O\u2019Neil $x\\af-mcp.exe')).toBe("'C:\\O\u2019\u2019Neil $x\\af-mcp.exe'");
    // A typographic double quote would end PowerShell's double-quoted string.
    expect(powershellWord('C:\\\u201Cq\u201D\\af-mcp.exe')).toBe("'C:\\\u201Cq\u201D\\af-mcp.exe'");
    // PowerShell reads `%` as itself.
    expect(powershellWord(String.raw`C:\%USERNAME%\af-mcp.exe`)).toBe(String.raw`"C:\%USERNAME%\af-mcp.exe"`);

    // cmd: each `%` outside the quotes, escaped; the backslash before it outside too.
    expect(cmdWord(String.raw`C:\%USERNAME%\af-mcp.exe`)).toBe(String.raw`"C:"\^%"USERNAME"^%"\af-mcp.exe"`);
    expect(cmdWord(String.raw`C:\My 100% tools\af-mcp.exe`)).toBe(String.raw`"C:\My 100"^%" tools\af-mcp.exe"`);
    expect(cmdWord(String.raw`C:\a%%b\af-mcp.exe`)).toBe(String.raw`"C:\a"^%^%"b\af-mcp.exe"`);
    expect(cmdWord(String.raw`C:\a\%x\af-mcp.exe`)).toBe(String.raw`"C:\a"\^%"x\af-mcp.exe"`);
    // cmd reads `$` and the backtick as themselves.
    expect(cmdWord(String.raw`C:\a$b\af-mcp.exe`)).toBe(String.raw`"C:\a$b\af-mcp.exe"`);

    // All three at once: each shell's own.
    const all = String.raw`C:\$a` + '`b' + String.raw`%PATH%\af-mcp.exe`;
    const [powershell, cmd] = setupForms('claudeCode', at(all));
    expect(powershell).toEqual({ text: `claude mcp add -s user assurance-forge -- '${all}'`, shell: 'powershell' });
    expect(cmd).toEqual({ text: 'claude mcp add -s user assurance-forge -- "C:\\$a`b"^%"PATH"^%"\\af-mcp.exe"', shell: 'cmd' });

    // The JSON forms go through no shell: one each, as JSON escapes it.
    expect(setupForms('claudeDesktop', at(all))).toEqual([{ text: setupText('claudeDesktop', at(all)) }]);
    expect(setupForms('other', at(all))).toEqual([{ text: all }]);
    // A POSIX shell expands nothing in single quotes: one form.
    expect(setupForms('claudeCode', { ...macos, path: '/Users/a$b/af-mcp' })).toEqual([
      { text: "claude mcp add -s user assurance-forge -- '/Users/a$b/af-mcp'" },
    ]);
  });

  // What cmd and a program's command line make of the cmd form, step by
  // step: no variable is expanded, the carets go, and the quotes and the
  // backslashes come out as the path (the Microsoft C runtime's rules).
  it('reads back as the path through cmd and the C runtime', () => {
    const env: Record<string, string> = { USERNAME: 'someone', PATH: 'C:\\Windows', A: 'x' };
    for (const path of [
      String.raw`C:\%USERNAME%\af-mcp.exe`,
      String.raw`C:\Users\%A%%PATH%\Assurance Forge\af-mcp.exe`,
      String.raw`C:\a\%x\%`,
      String.raw`C:\100% sure\af-mcp.exe`,
    ]) {
      expect(cRuntimeArgument(cmdCaretsOff(cmdPercents(cmdWord(path), env)))).toBe(path);
    }
  });

  // The same for PowerShell: a word in double quotes has its variables and
  // backtick escapes expanded; one in single quotes is read as written.
  it('reads back as the path through PowerShell', () => {
    const vars: Record<string, string> = { b: 'x', USERNAME: 'someone' };
    for (const path of [
      String.raw`C:\Users\a$b\Assurance Forge\af-mcp.exe`,
      String.raw`C:\it` + '`' + String.raw`s\af-mcp.exe`,
      String.raw`C:\O'Neil $b\af-mcp.exe`,
      String.raw`C:\Program Files\Assurance Forge\af-mcp.exe`,
      String.raw`C:\%USERNAME%\af-mcp.exe`,
    ]) {
      expect(powershellArgument(powershellWord(path), vars)).toBe(path);
    }
  });

  it('gives no path to copy where the application runs from a place that does not last', () => {
    for (const temporary of ['appImage', 'translocated'] as const) {
      for (const client of SETUP_CLIENTS) {
        expect(setupForms(client, { ...linux, temporary })).toEqual([]);
      }
    }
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

/** cmd's first phase on its command line: `%NAME%` of a variable set is replaced; any other is kept as it is, and the scan goes on from its closing `%`. */
function cmdPercents(line: string, env: Record<string, string>): string {
  let out = '';
  let at = 0;
  while (at < line.length) {
    const open = line.indexOf('%', at);
    if (open < 0) return out + line.slice(at);
    out += line.slice(at, open);
    const close = line.indexOf('%', open + 1);
    if (close < 0) return out + line.slice(open);
    const name = line.slice(open + 1, close);
    const value = Object.entries(env).find(([key]) => key.toUpperCase() === name.toUpperCase())?.[1];
    if (value !== undefined) {
      out += value;
      at = close + 1;
    } else {
      out += line.slice(open, close);
      at = close;
    }
  }
  return out;
}

/** cmd's second phase: outside double quotes a caret escapes the next character and is taken away. */
function cmdCaretsOff(line: string): string {
  let out = '';
  let quoted = false;
  for (let at = 0; at < line.length; at += 1) {
    const c = line[at];
    if (c === '"') quoted = !quoted;
    if (c === '^' && !quoted) {
      at += 1;
      out += line[at] ?? '';
    } else out += c;
  }
  return out;
}

/** The first argument of a command line as the Microsoft C runtime reads it. */
const BACKSLASH = '\\';

/** One word as PowerShell reads it: single-quoted as written (a doubled quote one); double-quoted with `$name` and backtick escapes expanded; bare as written but for `$name`. */
function powershellArgument(word: string, vars: Record<string, string>): string {
  const single = /^['‘’‚‛]/.exec(word);
  if (single) {
    const inside = word.slice(1, -1);
    return inside.replace(/(['‘’‚‛])\1/g, '$1');
  }
  const inside = /^"/.test(word) ? word.slice(1, -1) : word;
  return inside
    .replace(/`(.)/g, (_, c: string) => ({ n: '\n', t: '\t', '0': '\0' })[c] ?? c)
    .replace(/\$([A-Za-z_]\w*)/g, (_, name: string) => vars[name] ?? '');
}

function cRuntimeArgument(line: string): string {
  let out = '';
  let quoted = false;
  let at = 0;
  while (at < line.length) {
    const c = line[at];
    if (c === BACKSLASH) {
      let run = 0;
      while (line[at + run] === BACKSLASH) run += 1;
      if (line[at + run] === '"') {
        out += BACKSLASH.repeat(Math.floor(run / 2));
        if (run % 2 === 1) {
          out += '"';
          at += run + 1;
        } else at += run;
      } else {
        out += BACKSLASH.repeat(run);
        at += run;
      }
    } else if (c === '"') {
      if (quoted && line[at + 1] === '"') {
        out += '"';
        at += 2;
      } else {
        quoted = !quoted;
        at += 1;
      }
    } else if ((c === ' ' || c === '\t') && !quoted) {
      break;
    } else {
      out += c;
      at += 1;
    }
  }
  return out;
}
