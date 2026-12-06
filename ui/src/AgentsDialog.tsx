// View ▸ Agents (MCP)… (milestone 5, steps 2 and 3; DL5, DL10, WL11): the
// setting that lets the user's own agents reach the case open here, what it
// means, in the browser the code that pairs the page with the agent's
// af-mcp, and each client that has called with what it may do and its
// latest requests. Never the case's text: the requests are tools, times and
// codes.

import { Button, Checkbox, Dialog, HelpTip } from './design';
import type { AgentClient, Agents, AgentsPairing } from './core/Core';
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

export function AgentsDialog({
  agents,
  t,
  time,
  onSet,
  onCopy,
  onClose,
}: {
  agents: Agents;
  t: T;
  /** A time in the interface language. */
  time: (at: number) => string;
  onSet: (on: boolean) => void;
  /** Copies the pairing code as it is shown. */
  onCopy: (code: string) => void;
  onClose: () => void;
}) {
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
