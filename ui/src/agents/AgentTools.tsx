// The AI tools on this computer that the desktop sets up itself (#1619,
// DI16): each with how it is set up now and at most one action. Connect,
// Replace and Remove show first what changes, as the shell will do it; the
// shell finds the settings and af-mcp, and the page names the tool alone.
// VS Code and Cursor have their install link instead, which they ask about.

import { useCallback, useEffect, useRef, useState } from 'react';
import { Button, CodeBlock, Dialog, HelpTip, PropertyGrid, PropertyRow, Status } from '../design';
import type { AgentFile, AgentServer, AgentTool, AgentToolName, AgentTools as Tools } from '../core/Core';
import type { MessageKey } from '../i18n/messages';
import { SERVER_NAME } from './agentSetup';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

const NAMES: Record<AgentToolName, string> = { claudeDesktop: 'Claude Desktop', claudeCode: 'Claude Code', codex: 'Codex' };

/** What a tool's button does, by how it is set up; none where there is nothing to do. */
export type ToolAction = 'connect' | 'replace' | 'remove' | 'disconnect' | 'update' | 'byHand';

export function toolAction(tool: AgentTool, bundle: boolean): ToolAction | null {
  switch (tool.state) {
    case 'notConnected':
      return 'connect';
    case 'connected':
      return 'disconnect';
    case 'other':
      return 'replace';
    case 'package':
      return tool.also ? 'remove' : tool.older && bundle && tool.tool === 'claudeDesktop' ? 'update' : null;
    case 'unreadable':
    case 'noProgram':
      return 'byHand';
    default:
      return null;
  }
}

/** Whether the user's own agent has our server from this tool's settings, a bundle or a plugin: another setup would run it twice. */
export function toolHasServer(tool: AgentTool | undefined): boolean {
  return tool !== undefined && ['connected', 'other', 'package'].includes(tool.state);
}

const ACTION: Record<ToolAction, MessageKey> = {
  connect: 'agentToolConnect',
  replace: 'agentToolReplace',
  remove: 'agentToolRemove',
  disconnect: 'agentToolDisconnect',
  update: 'agentToolUpdate',
  byHand: 'agentToolByHand',
};
const ACTION_LABEL: Record<ToolAction, MessageKey> = {
  connect: 'agentToolConnectLabel',
  replace: 'agentToolReplaceLabel',
  remove: 'agentToolRemoveLabel',
  disconnect: 'agentToolDisconnectLabel',
  update: 'agentToolUpdateLabel',
  byHand: 'agentToolByHandLabel',
};
type Asked = 'connect' | 'replace' | 'remove' | 'disconnect';
const TITLE: Record<Asked, MessageKey> = {
  connect: 'agentToolConnectTitle',
  replace: 'agentToolReplaceTitle',
  remove: 'agentToolRemoveTitle',
  disconnect: 'agentToolDisconnectTitle',
};
const CONFIRM: Record<Asked, MessageKey> = {
  connect: 'agentToolConnectDo',
  replace: 'agentToolReplaceDo',
  remove: 'agentToolRemoveDo',
  disconnect: 'agentToolDisconnect',
};

function stateText(tool: AgentTool, t: T): { tone: 'neutral' | 'success' | 'warning'; text: string } {
  switch (tool.state) {
    case 'absent':
      return { tone: 'neutral', text: t('agentToolAbsent') };
    case 'notConnected':
      return { tone: 'neutral', text: t('agentToolNotConnected') };
    case 'connected':
      return { tone: 'success', text: t('agentToolConnected') };
    case 'other':
      return { tone: 'warning', text: t('agentToolOther') };
    case 'package': {
      const plugin = tool.tool === 'claudeCode';
      if (tool.also) return { tone: 'warning', text: t(plugin ? 'agentToolTwicePlugin' : 'agentToolTwiceBundle') };
      if (plugin) return { tone: 'success', text: t('agentToolPlugin') };
      return tool.older
        ? { tone: 'warning', text: t('agentToolBundleOlder', { version: tool.version ?? '' }) }
        : { tone: 'success', text: t('agentToolBundle', { version: tool.version ?? '' }) };
    }
    case 'unreadable':
      return { tone: 'warning', text: t('agentToolUnreadable') };
    case 'noProgram':
      return { tone: 'warning', text: t('agentToolNoProgram') };
  }
}

/** The commands Claude Code is given, as the shell gives them: it keeps its settings itself. */
function claudeCommands(tool: AgentTool, asked: Asked): string {
  const lines: string[] = [];
  if (asked !== 'connect') lines.push(`claude mcp remove -s user ${SERVER_NAME}`);
  if (asked === 'connect' || asked === 'replace') lines.push(`claude mcp add -s user ${SERVER_NAME} -- ${tool.runs}`);
  return lines.join('\n');
}

/** The entry that goes: what the tool starts now. */
function goes(tool: AgentTool): string {
  if (tool.state === 'other') return tool.command;
  if (tool.state === 'package') return tool.also ?? '';
  return tool.runs;
}

/** What the user is shown before a tool's settings change: the shell's own plan, nothing cut. */
function ConfirmTool({ tool, asked, t, onConfirm, onClose }: { tool: AgentTool; asked: Asked; t: T; onConfirm: () => void; onClose: () => void }) {
  const client = NAMES[tool.tool];
  const adds = asked === 'connect' || asked === 'replace';
  return (
    <Dialog
      title={t(TITLE[asked], { client })}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      description={adds ? t('agentToolConfirmText', { client }) : undefined}
      className="af-agent-tool-confirm"
      actions={(close) => (
        <>
          <Button onClick={close} data-testid="agent-tool-cancel">
            {t('cancel')}
          </Button>
          <Button
            variant="primary"
            data-testid="agent-tool-confirm"
            onClick={() => {
              onConfirm();
              close();
            }}
          >
            {t(CONFIRM[asked])}
          </Button>
        </>
      )}
    >
      <PropertyGrid data-values="text" data-testid="agent-tool-plan">
        <PropertyRow label={t('agentToolChanges')} value={tool.settings} mono data-testid="agent-tool-settings" />
        {asked !== 'connect' && <PropertyRow label={t(asked === 'replace' ? 'agentToolReplaces' : 'agentToolRemoves')} value={goes(tool)} mono data-testid="agent-tool-goes" />}
        {adds && <PropertyRow label={t('agentToolRuns')} value={tool.runs} mono data-testid="agent-tool-runs" />}
        {tool.copy && <PropertyRow label={t('agentToolCopy')} value={tool.copy} mono data-testid="agent-tool-copy" />}
      </PropertyGrid>
      {tool.tool === 'claudeCode' && (
        <CodeBlock label={t('agentToolCommands')} data-testid="agent-tool-commands">
          {claudeCommands(tool, asked)}
        </CodeBlock>
      )}
    </Dialog>
  );
}

const FAILED: Record<string, MessageKey> = {
  'agent-tool-changed': 'agentToolFailedChanged',
  'agent-tool-unwritten': 'agentToolFailedUnwritten',
  'agent-tool-command': 'agentToolFailedCommand',
  'agent-tool-unreadable': 'agentToolFailedUnreadable',
};

export function AgentToolList({
  tools: link,
  server,
  t,
  onTools,
  onOpenFile,
  onByHand,
}: {
  tools: Tools;
  server: AgentServer;
  t: T;
  /** The tools as they were last read. */
  onTools: (tools: AgentTool[]) => void;
  onOpenFile: (which: AgentFile) => void;
  /** The text to copy for a tool the application cannot connect. */
  onByHand: (tool: AgentToolName) => void;
}) {
  const [tools, setTools] = useState<AgentTool[] | null>(null);
  const [asked, setAsked] = useState<{ tool: AgentTool; action: Asked } | null>(null);
  const [busy, setBusy] = useState<AgentToolName | null>(null);
  /** What the last action on each tool came to, beside it; keyed, so the same words twice are said twice. */
  const [came, setCame] = useState<Partial<Record<AgentToolName, { text: string; failed: boolean; key: number }>>>({});
  const [focusName, setFocusName] = useState<AgentToolName | null>(null);
  const names = useRef(new Map<AgentToolName, HTMLElement>());
  const list = useRef<HTMLUListElement>(null);
  /** The latest read: an older one that answers later is dropped. */
  const reads = useRef(0);
  const told = useRef(onTools);
  useEffect(() => {
    told.current = onTools;
  });
  const read = useCallback(async () => {
    reads.current += 1;
    const mine = reads.current;
    const found = await link.look().catch(() => [] as AgentTool[]);
    if (mine !== reads.current) return;
    // A button in use that would become another: its tool's name takes the focus, so the next press does not do what
    // the button did not say.
    const row = document.activeElement?.closest<HTMLElement>('[data-tool]');
    const held = row && list.current?.contains(row) && document.activeElement instanceof HTMLButtonElement ? row : null;
    if (held) {
      const now = found.find((each) => each.tool === held.dataset.tool);
      if (now && (toolAction(now, !!server.bundle) ?? '') !== held.dataset.action) setFocusName(now.tool);
    }
    setTools(found);
    told.current(found);
  }, [link, server.bundle]);
  useEffect(() => {
    void read();
    // Back from the tool, where the user may have changed it.
    const again = () => void read();
    window.addEventListener('focus', again);
    return () => {
      window.removeEventListener('focus', again);
      reads.current += 1;
    };
  }, [read]);
  useEffect(() => {
    if (!focusName) return;
    names.current.get(focusName)?.focus();
    setFocusName(null);
  }, [focusName, tools]);

  const act = (tool: AgentTool, action: Asked) => {
    const client = NAMES[tool.tool];
    setBusy(tool.tool);
    const say = (text: string, failed: boolean) => setCame((last) => ({ ...last, [tool.tool]: { text, failed, key: (last[tool.tool]?.key ?? 0) + 1 } }));
    const seen = tool.state === 'other' ? tool.command : tool.state === 'package' ? tool.also : null;
    const run = action === 'disconnect' ? link.disconnect(tool.tool) : link.connect(tool.tool, seen);
    void run
      .then(
        () => {
          const restart = tool.tool === 'claudeDesktop';
          const said: MessageKey =
            action === 'connect' || action === 'replace' ? (restart ? 'agentToolDoneRestart' : 'agentToolDone') : restart ? 'agentToolGoneRestart' : 'agentToolGone';
          say(t(said, { client }), false);
          setFocusName(tool.tool);
        },
        (error: unknown) => {
          const code = typeof error === 'string' ? error : error instanceof Error ? error.message : '';
          say(t(FAILED[code] ?? 'agentToolFailedChanged', { client, file: tool.settings ?? '' }), true);
        },
      )
      // As the settings are now, whatever came of it.
      .then(read)
      .finally(() => setBusy(null));
  };
  const press = (tool: AgentTool, action: ToolAction) => {
    if (action === 'update') onOpenFile('bundle');
    else if (action === 'byHand') onByHand(tool.tool);
    // Nothing of the user's own goes with it, and Connect brings it back: no question.
    else if (action === 'disconnect' && tool.state === 'connected' && tool.args.length === 0) act(tool, 'disconnect');
    else setAsked({ tool, action });
  };

  return (
    <>
      <ul className="af-agent-tools" ref={list} data-testid="agent-tools" aria-label={t('agentsSetup')} aria-busy={tools === null}>
        {tools === null && (
          <li className="datum-meta" data-testid="agent-tools-checking">
            {t('agentToolChecking')}
          </li>
        )}
        {tools?.map((tool) => {
          const client = NAMES[tool.tool];
          const action = toolAction(tool, !!server.bundle);
          const { tone, text } = stateText(tool, t);
          const result = came[tool.tool];
          const tip =
            tool.state === 'package' && !tool.also
              ? t(tool.tool === 'claudeCode' ? 'agentToolPluginTip' : 'agentToolBundleTip')
              : tool.state === 'unreadable'
                ? t('agentToolUnreadableTip', { client, file: tool.settings ?? '' })
                : null;
          return (
            <li key={tool.tool} data-testid="agent-tool" data-tool={tool.tool} data-state={tool.state} data-action={action ?? ''}>
              <span className="af-agent-tool-text">
                <strong
                  tabIndex={-1}
                  ref={(name) => {
                    if (name) names.current.set(tool.tool, name);
                    else names.current.delete(tool.tool);
                  }}
                >
                  {client}
                </strong>
                <span className="af-agent-tool-state">
                  <Status tone={tone} data-testid="agent-tool-state">
                    {text}
                  </Status>
                  {tip && <HelpTip label={t('agentToolAbout', { client })} text={tip} data-testid="agent-tool-tip" />}
                </span>
                <span className="af-agent-tool-came" role="status" data-testid="agent-tool-came">
                  {result && (result.failed ? <Status key={result.key} tone="error">{result.text}</Status> : <span key={result.key}>{result.text}</span>)}
                </span>
              </span>
              {action && (
                <Button loading={busy === tool.tool} unavailable={busy !== null && busy !== tool.tool} aria-label={t(ACTION_LABEL[action], { client })} data-testid="agent-tool-act" onClick={() => press(tool, action)}>
                  {t(ACTION[action])}
                </Button>
              )}
            </li>
          );
        })}
        {(['vscode', 'cursor'] as const).map((which) => {
          const client = which === 'vscode' ? 'VS Code' : 'Cursor';
          return (
            <li key={which} data-testid="agent-tool-install" data-client={which}>
              <strong className="af-agent-tool-text">{client}</strong>
              <span className="af-agent-tool-install">
                <Button data-testid="agents-install-open" onClick={() => onOpenFile(which)}>
                  {t('agentsInstall', { client })}
                </Button>
                <HelpTip label={t('agentsInstallAbout', { client })} text={t('agentsInstallTip', { client })} data-testid="agents-install-tip" />
              </span>
            </li>
          );
        })}
      </ul>
      {asked && (
        <ConfirmTool tool={asked.tool} asked={asked.action} t={t} onConfirm={() => act(asked.tool, asked.action)} onClose={() => setAsked(null)} />
      )}
    </>
  );
}
