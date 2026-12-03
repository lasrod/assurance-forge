// The application's question about an agent (milestone 5, step 2; DL6,
// DL7): whether a client may read the case open, or file in its review. The
// question is the application's, not the client's: elicitation is not
// relied on. Escape is Not now, the answer that lets nothing through.

import { Button, Dialog } from './design';
import { clientName } from './AgentsDialog';
import type { AgentAnswer, AgentAsk } from './core/Core';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function AgentAskDialog({
  ask,
  caseName,
  t,
  onAnswer,
}: {
  ask: AgentAsk | null;
  /** The case open, by its file name. */
  caseName: string;
  t: T;
  onAnswer: (id: string, answer: AgentAnswer) => void;
}) {
  // Shown by its title, meant for people, when it gives one.
  const given = ask ? (ask.title ?? ask.client) : '';
  const client = clientName(given, t);
  const reading = ask?.need === 'read';
  const answer = (given: AgentAnswer) => {
    if (ask) onAnswer(ask.id, given);
  };
  return (
    <Dialog
      role="alertdialog"
      title={reading ? t('agentsAskReadTitle', { client, case: caseName }) : t('agentsAskFileTitle', { client })}
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) answer('notNow');
      }}
      actions={() => (
        <>
          <Button data-testid="agent-ask-not-now" onClick={() => answer('notNow')}>
            {t('agentsNotNow')}
          </Button>
          <Button data-testid="agent-ask-lasting" onClick={() => answer(reading ? 'whileOpen' : 'always')}>
            {t(reading ? 'agentsWhileOpen' : 'agentsAlways')}
          </Button>
          <Button variant="primary" data-testid="agent-ask-once" onClick={() => answer('once')}>
            {t('agentsOnce')}
          </Button>
        </>
      )}
    >
      <p data-testid="agent-ask-text">{reading ? t('agentsAskReadText', { client }) : t('agentsAskFileText', { client })}</p>
      {/* The one moment the user decides whether this case's text reaches a
          model: a case may carry text aimed at their agent (MF10, DL6). */}
      {reading && <p data-testid="agent-ask-caution">{t('agentsAskReadCaution')}</p>}
      {/* A client that gives no name has none to doubt. */}
      {ask && given.trim() !== '' && <p className="datum-meta">{t('agentsClientName', { client })}</p>}
    </Dialog>
  );
}
