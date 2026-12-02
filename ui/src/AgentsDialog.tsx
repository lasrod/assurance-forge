// View ▸ Agents (MCP)… (milestone 5, step 2; DL5, DL10): the setting that
// lets the user's own agents reach the case open here, what it means, and
// each client that has called with what it may do and its latest requests.
// Never the case's text: the requests are tools, times and codes.

import { Button, Checkbox, Dialog } from './design';
import type { AgentClient, Agents } from './core/Core';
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

export function AgentsDialog({
  agents,
  t,
  time,
  onSet,
  onClose,
}: {
  agents: Agents;
  t: T;
  /** A time in the interface language. */
  time: (at: number) => string;
  onSet: (on: boolean) => void;
  onClose: () => void;
}) {
  const state = !agents.on ? t('agentsOff') : agents.failed ? t('agentsFailed', { code: agents.failed }) : t('agentsListening');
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
      <p>{t('agentsIntro')}</p>
      <Checkbox
        label={t('agentsOn')}
        checked={agents.on}
        data-testid="agents-on"
        onChange={(event) => onSet(event.target.checked)}
      />
      <p className="datum-meta" role="status" data-testid="agents-state">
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
