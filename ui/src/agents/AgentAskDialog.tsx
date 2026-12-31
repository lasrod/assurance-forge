// The application's question about an agent (milestone 5, step 2; DL6,
// DL7): whether a client may read the case open, or file in its review, or
// save the case and its review (SG7 of the agent save plan), or read the
// files the case cites (#1025), never for longer than the case is open. The
// question is the application's, not the client's: elicitation is not
// relied on. Escape is Not now, the answer that lets nothing through. Its
// words are few (DAA1 to DAA3 of docs/roadmap/ui-text.md), but the caution
// before an agent reads stays on screen as one sentence (UT10). A question
// to read also asks, apart and unticked, whether to include the user's
// pattern library (TP15, #900): read access to the case alone never shows
// it, as its folders may hold patterns that have nothing to do with the
// case, and what an agent reads goes to its model provider. Once an agent
// has filed a batch of findings on the case, the question whether
// it may file another batch of the same size (ASVS V2.4.1, #1151): two
// answers, Not now and Allow, never one that lasts.

import { useState, type MouseEvent } from 'react';
import { Button, Checkbox, Dialog, HelpTip, TriangleExclamationPoint } from '../design';
import { clientName } from './agentNames';
import { loadFindingsCap } from './agents';
import type { AgentAnswer, AgentAsk } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function AgentAskDialog({
  ask,
  sessions = 1,
  caseName,
  read = caseName,
  t,
  onAnswer,
}: {
  ask: AgentAsk | null;
  /** How many sessions of the client wait on the same question, this one's among them. */
  sessions?: number;
  /** The case open, by its file name. */
  caseName: string;
  /** What an agent let to read reads: the case, with what a view adds to it. */
  read?: string;
  t: T;
  /** The answer, with whether the user included their pattern library: only ever for a question to read. */
  onAnswer: (id: string, answer: AgentAnswer, library: boolean) => void;
}) {
  // Unticked for each question: a choice made for one is never another's.
  const [library, setLibrary] = useState<{ id: string; included: boolean } | null>(null);
  // Nor once it has gone: a core started in the last one's place numbers its questions from A1 again.
  if (!ask && library) setLibrary(null);
  // Shown by its title, meant for people, when it gives one.
  const given = ask ? (ask.title ?? ask.client) : '';
  const client = clientName(given, t);
  const reading = ask?.need === 'read';
  const saving = ask?.need === 'save';
  const citing = ask?.need === 'citedFiles';
  // Another batch of findings (#1151): the batch the core asks to allow,
  // which Allow grants, and the number filed.
  const more = ask?.need === 'moreFindings';
  // The core always gives it; the cap kept, should one ever come without.
  const batch = ask?.batch ?? loadFindingsCap();
  // Each of these lasts no longer than the case is open, never Always.
  const whileOpen = reading || saving || citing;
  const included = reading && library !== null && library.id === ask?.id && library.included;
  // The question one of several sessions was let in by: the last of the
  // others is said to be another's, as it looks the same (#1735).
  const [allowed, setAllowed] = useState<{ client: string; need: AgentAsk['need'] } | null>(null);
  const another = sessions === 1 && ask !== null && allowed?.client === ask.client && allowed.need === ask.need;
  const answer = (given: AgentAnswer) => {
    if (!ask) return;
    setLibrary(null);
    setAllowed(given === 'once' && sessions > 1 ? { client: ask.client, need: ask.need } : null);
    onAnswer(ask.id, given, given !== 'notNow' && included);
  };
  // The next question's buttons are where the last one's were: the second
  // click of a double click, whose detail is 2, would answer it unread. A
  // key's press finds the focus on the dialog and not on a button.
  const press = (event: MouseEvent, given: AgentAnswer) => {
    if (event.detail < 2) answer(given);
  };
  return (
    <Dialog
      // Each question a dialog of its own: one waiting takes the answered
      // one's place opened anew, its name and text read and the focus on
      // it, never left on the button just pressed, where a second Enter
      // would grant a question unread.
      key={ask?.id ?? 'none'}
      role="alertdialog"
      title={
        reading
          ? t('agentsAskReadTitle', { client, case: read })
          : saving
            ? t('agentsAskSaveTitle', { client, case: caseName })
            : citing
              ? t('agentsAskCitedTitle', { client, case: caseName })
              : more
                ? t('agentsAskMoreTitle', { client, count: batch })
                : t('agentsAskFileTitle', { client })
      }
      // A client that gives no name has none to doubt; one that does is
      // warned of by its name, in the title (DL7).
      toggletip={
        ask && given.trim() !== '' ? (
          <HelpTip
            tone="warning"
            warningLead={t('warningLead')}
            label={t('agentsClientNameAbout', { client })}
            text={t('agentsClientName')}
            data-testid="agent-ask-name-tip"
          />
        ) : undefined
      }
      open={ask !== null}
      onOpenChange={(next) => {
        if (!next) answer('notNow');
      }}
      actions={() => (
        <>
          <Button data-testid="agent-ask-not-now" onClick={(event) => press(event, 'notNow')}>
            {t('agentsNotNow')}
          </Button>
          {/* Saving and reading cited files last no longer than the case is open, never Always (SG7, #1025); another
              batch of findings is one batch, never lasting (#1151). */}
          {!more && (
            <Button data-testid="agent-ask-lasting" onClick={(event) => press(event, whileOpen ? 'whileOpen' : 'always')}>
              {t(whileOpen ? 'agentsWhileOpen' : 'agentsAlways')}
            </Button>
          )}
          <Button variant="primary" data-testid="agent-ask-once" onClick={(event) => press(event, 'once')}>
            {more ? t('agentsAllowMore', { count: batch }) : t('agentsForThisSession')}
          </Button>
        </>
      )}
    >
      <p data-testid="agent-ask-text">
        {reading
          ? t('agentsAskReadText', { client })
          : saving
            ? t('agentsAskSaveText')
            : citing
              ? t('agentsAskCitedText')
              : more
                ? t('agentsAskMoreText', { count: ask?.filed ?? 0 })
                : t('agentsAskFileText', { client })}
      </p>
      {/* The next session's question looks the same: that this is one of several is said, and whom an answer is for (#1735). */}
      {(sessions > 1 || another) && (
        <p data-testid="agent-ask-sessions">{another ? t('agentsAskAnother', { client }) : t('agentsAskSessions', { client, count: sessions })}</p>
      )}
      {/* The one moment the user decides whether this case's text reaches a
          model: a case may carry text aimed at their agent (MF10, DL6). Not
          hidden behind a click (UT10), and not by its sign's colour alone. */}
      {reading && (
        <p className="af-warning-line" data-testid="agent-ask-caution">
          <TriangleExclamationPoint aria-hidden size="1em" className="af-warning-sign" />
          <span>
            <span className="datum-visually-hidden">{t('warningLead')} </span>
            {t('agentsAskReadCaution')}
          </span>
        </p>
      )}
      {/* The library apart from the case: unticked, what it sends behind its (?) (#900). */}
      {reading && ask && (
        <Checkbox
          label={t('agentsAskLibrary')}
          toggletip={<HelpTip label={t('agentsAskLibraryAbout')} text={t('agentsAskLibraryTip', { client })} data-testid="agent-ask-library-tip" />}
          checked={included}
          data-testid="agent-ask-library"
          onChange={(event) => setLibrary({ id: ask.id, included: event.target.checked })}
        />
      )}
    </Dialog>
  );
}
