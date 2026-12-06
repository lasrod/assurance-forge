// View ▸ Agents (MCP)… (milestone 5, steps 2 to 4; DL5, DL10, WL11, RA17):
// the setting that lets the user's own agents reach the case open here,
// what it means, in the browser the code that pairs the page with the
// agent's af-mcp, the setup of each client, and each client that has
// called with what it may do and its latest requests. Never the case's
// text: the requests are tools, times and codes.

import { useState } from 'react';
import { Button, Checkbox, Dialog, HelpTip, SegmentedControl } from './design';
import { SETUP_CLIENTS, setupText, type SetupClient } from './agentSetup';
import type { AgentClient, AgentServer, Agents, AgentsPairing } from './core/Core';
import { shownCode } from './core/webAgents';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A client by its name, or as unnamed: the name is what it says it is (DL7). */
export function clientName(name: string, t: T): string {
  return name.trim() === '' ? t('agentsUnnamed') : name;
}

function requestText(request: AgentClient['requests'][number], time: (at: number) => string, t: T): string {
  return request.code
    ? t('agentsRequestRefused', { tool: request.tool, time: time(request.at), code: request.code })
    : t('agentsRequest', { tool: request.tool, time: time(request.at) });
}

/** What the browser's pairing has come to, said in the status line (WL11). */
export function pairingText(pairing: AgentsPairing, t: T): string {
  switch (pairing.state) {
    case 'connected':
      return t('agentsWebConnected');
    case 'blocked':
      return t('agentsWebBlocked');
    case 'refused':
      if (pairing.refused === 'AF-MCP-020') return t('agentsWebNotPaired');
      if (pairing.refused === 'AF-MCP-021') return t('agentsWebMismatch');
      if (pairing.refused === 'AF-MCP-022') return t('agentsWebAnotherPage');
      return t('agentsWebRefused', { code: pairing.refused ?? '' });
    default:
      return t('agentsWebDialing');
  }
}

/** A client's name as the setup shows it: a product's own, but for any other. */
export function setupClientName(client: SetupClient, t: T): string {
  switch (client) {
    case 'claudeCode':
      return 'Claude Code';
    case 'claudeDesktop':
      return 'Claude Desktop';
    case 'vscode':
      return 'VS Code';
    case 'other':
      return t('agentsSetupOther');
  }
}

const SETUP_TIPS: Record<SetupClient, 'agentsSetupClaudeCodeTip' | 'agentsSetupClaudeDesktopTip' | 'agentsSetupVsCodeTip' | 'agentsSetupOtherTip'> = {
  claudeCode: 'agentsSetupClaudeCodeTip',
  claudeDesktop: 'agentsSetupClaudeDesktopTip',
  vscode: 'agentsSetupVsCodeTip',
  other: 'agentsSetupOtherTip',
};

export function AgentsDialog({
  agents,
  server,
  web,
  t,
  time,
  onSet,
  onCopy,
  onCopySetup,
  onClose,
}: {
  agents: Agents;
  /** af-mcp beside the desktop application; null in the browser, which names the program. */
  server: AgentServer | null;
  /** The browser's dialog, which says where af-mcp comes from. */
  web: boolean;
  t: T;
  /** A time in the interface language. */
  time: (at: number) => string;
  onSet: (on: boolean) => void;
  /** Copies the pairing code as it is shown. */
  onCopy: (code: string) => void;
  /** Copies a client's setup as it is shown, naming the client. */
  onCopySetup: (text: string, client: string) => void;
  onClose: () => void;
}) {
  const [client, setClient] = useState<SetupClient>('claudeCode');
  const setup = setupText(client, server);
  const clientShown = setupClientName(client, t);
  const pairing = agents.on ? (agents.pairing ?? null) : null;
  // The checkbox says on or off; the line says only what it does not: a
  // link that failed, or the browser's pairing (DAg3 of docs/roadmap/ui-text.md).
  const state = !agents.on ? '' : agents.failed ? t('agentsFailed', { code: agents.failed }) : pairing ? pairingText(pairing, t) : '';
  return (
    <Dialog
      title={t('agentsTitle')}
      open
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      className="af-agents-dialog"
      actions={(close) => (
        <Button variant="primary" data-testid="agents-close" onClick={close}>
          {t('agentsClose')}
        </Button>
      )}
    >
      {/* What agents can do, behind a (?) by the checkbox (DAg1). */}
      <Checkbox
        label={t('agentsOn')}
        toggletip={<HelpTip label={t('agentsAbout')} text={t('agentsTip')} data-testid="agents-tip" />}
        checked={agents.on}
        data-testid="agents-on"
        onChange={(event) => onSet(event.target.checked)}
      />
      {pairing && (
        <p className="af-agents-pairing" data-testid="agents-pairing">
          <span>
            {t('agentsPairing')}
            <HelpTip label={t('agentsPairingAbout')} text={t('agentsPairingTip')} data-testid="agents-pairing-tip" />
          </span>{' '}
          <code className="af-agents-code" data-testid="agents-pairing-code">
            {shownCode(pairing.code)}
          </code>{' '}
          <Button data-testid="agents-pairing-copy" onClick={() => onCopy(shownCode(pairing.code))}>
            {t('agentsPairingCopy')}
          </Button>
        </p>
      )}
      <p className="datum-meta" role="status" data-testid="agents-state" data-pairing={pairing?.state}>
        {state}
      </p>
      {/* The setup of each client (RA17): what Copy gives is what is shown. */}
      {/* The (?) beside the heading, so it is not part of its name. */}
      <div className="af-heading-tip">
        <h4>{t('agentsSetup')}</h4>
        {web && <HelpTip label={t('agentsSetupWebAbout')} text={t('agentsSetupWebTip')} data-testid="agents-setup-web-tip" />}
      </div>
      <SegmentedControl<SetupClient>
        legend={t('agentsSetupClient')}
        name="agents-setup-client"
        options={SETUP_CLIENTS.map((value) => ({ value, label: setupClientName(value, t) }))}
        value={client}
        onChange={setClient}
      />
      <div className="af-agents-setup" data-testid="agents-setup" data-client={client}>
        <pre className="af-agents-setup-text" data-testid="agents-setup-text">
          <code>{setup}</code>
        </pre>
        <span className="af-agents-setup-actions">
          <Button
            data-testid="agents-setup-copy"
            aria-label={t('agentsSetupCopyLabel', { client: clientShown })}
            onClick={() => onCopySetup(setup, clientShown)}
          >
            {t('agentsSetupCopy')}
          </Button>
          <HelpTip label={t('agentsSetupAbout', { client: clientShown })} text={t(SETUP_TIPS[client])} data-testid="agents-setup-tip" />
        </span>
      </div>
      {/* The desktop that cannot find af-mcp beside it, or could not say where it is. */}
      {!web && !server?.found && (
        <p className="datum-meta" role="status" data-testid="agents-setup-missing">
          {t('agentsSetupMissing')}
        </p>
      )}
      <h4>{t('agentsClients')}</h4>
      {agents.clients.length === 0 ? (
        <p className="datum-meta" data-testid="agents-none">
          {t('agentsNone')}
        </p>
      ) : (
        <ul className="af-agents-clients" data-testid="agents-clients">
          {agents.clients.map((client) => (
            <li key={client.name} data-testid="agents-client" data-client={client.name}>
              <strong>{clientName(client.title ?? client.name, t)}</strong>{' '}
              <span className="datum-meta">
                {t(client.reads ? 'agentsReads' : 'agentsReadsNot')} · {t(client.files ? 'agentsFiles' : 'agentsFilesNot')}
              </span>
              {client.requests.length > 0 && (
                <ol className="af-agents-requests" reversed>
                  {[...client.requests].reverse().map((request, index) => (
                    <li key={`${request.at}-${index}`} className="datum-meta">
                      {requestText(request, time, t)}
                    </li>
                  ))}
                </ol>
              )}
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  );
}
