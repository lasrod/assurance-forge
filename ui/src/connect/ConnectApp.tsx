// Assurance Forge Connect's window (#1621): the AI tools on this computer,
// each connected to the af-mcp installed with this program, for a person who
// uses Assurance Forge in the browser. The list is the desktop
// application's own (agents/AgentTools.tsx, DI16), and the text to copy its
// text; no case is here and nothing of one is read.

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Button, DatumRoot, HelpTip, Section, SegmentedControl, Status } from '../design';
import type { AgentFile, AgentServer } from '../core/Core';
import { translate, type Language, type MessageKey } from '../i18n/messages';
import { AgentToolList } from '../agents/AgentTools';
import { SETUP_TIPS, setupClientName, shellName } from '../agents/AgentsDialog';
import { SETUP_CLIENTS, setupForms, type SetupClient } from '../agents/agentSetup';
import { BrandMark } from '../shell/BrandMark';
import type { ConnectShell } from './shell';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function ConnectApp({ shell, language }: { shell: ConnectShell; language: Language }) {
  const t = useCallback<T>((key, values) => translate(language, key, values), [language]);
  /** af-mcp beside this program; undefined until the shell has said. */
  const [server, setServer] = useState<AgentServer | null | undefined>(undefined);
  const [version, setVersion] = useState('');
  const [byHand, setByHand] = useState(false);
  const [client, setClient] = useState<SetupClient>('claudeDesktop');
  const [focusText, setFocusText] = useState(false);
  /** What the last button came to; keyed, so the same words twice are said twice. */
  const [said, setSaid] = useState<{ text: string; failed: boolean; key: number } | null>(null);
  const setups = useRef<HTMLDivElement>(null);
  // A clipboard permission prompt or a slow shell can answer after
  // another action. Only the latest action may speak in the footer.
  const latest = useRef(0);
  const clearFeedback = useCallback(() => {
    latest.current += 1;
    setSaid(null);
  }, []);
  const choose = (tool: SetupClient) => {
    clearFeedback();
    setClient(tool);
  };
  // What the footer said of the button before is not said of the tool changed now.
  const tools = useMemo<ConnectShell['tools']>(
    () => ({
      look: () => shell.tools.look(),
      connect: (...asked) => {
        clearFeedback();
        return shell.tools.connect(...asked);
      },
      disconnect: (...asked) => {
        clearFeedback();
        return shell.tools.disconnect(...asked);
      },
    }),
    [shell, clearFeedback],
  );
  useEffect(() => {
    shell.server().then(setServer, () => setServer(null));
    shell.version().then(setVersion, () => undefined);
  }, [shell]);
  useEffect(() => {
    if (!focusText || !byHand) return;
    setups.current?.querySelector<HTMLElement>('pre')?.focus();
    setFocusText(false);
  }, [focusText, byHand, client]);
  const report = (action: Promise<void>, success: string | null, failure: string) => {
    clearFeedback();
    const key = latest.current;
    void action.then(
      () => {
        if (key === latest.current && success !== null) setSaid({ key, text: success, failed: false });
      },
      () => {
        if (key === latest.current) setSaid({ key, text: failure, failed: true });
      },
    );
  };
  const open = (which: AgentFile) => {
    const name = which === 'vscode' ? 'VS Code' : which === 'cursor' ? 'Cursor' : null;
    report(
      shell.openFile(which),
      name ? t('agentsInstallOpened', { client: name }) : t('connectBundleAsked'),
      name ? t('agentsInstallNotOpened', { client: name }) : t('connectBrowserUnopened'),
    );
  };
  const copy = (text: string, named: string) => {
    report(
      Promise.resolve().then(() => navigator.clipboard.writeText(text)),
      t('agentsSetupCopied', { client: named }),
      t('packetCopyFailed'),
    );
  };
  const usable = server?.found && !server.temporary ? server : null;
  const shown = setupClientName(client, t);
  return (
    <DatumRoot app className="af-connect" lang={language}>
      <main>
        <header className="af-connect-title">
          <BrandMark className="af-connect-mark" />
          <h1>Assurance Forge Connect</h1>
          <span className="datum-meta" data-testid="connect-version">
            {version}
          </span>
        </header>
        <div className="af-heading-tip">
          <h2>{t('agentsSetup')}</h2>
          <HelpTip label={t('agentToolsAbout')} text={t('connectTip')} data-testid="connect-tip" />
        </div>
        {usable && (
          <>
            <AgentToolList
              tools={tools}
              server={usable}
              t={t}
              onTools={() => undefined}
              onOpenFile={open}
              onByHand={(tool) => {
                choose(tool);
                setByHand(true);
                setFocusText(true);
              }}
            />
            <Section title={t('agentToolsByHand')} level={3} open={byHand} onOpenChange={setByHand} className="af-agents-by-hand" data-testid="connect-by-hand">
              <SegmentedControl<SetupClient>
                legend={t('agentsSetupClient')}
                name="connect-setup-client"
                options={SETUP_CLIENTS.map((value) => ({ value, label: setupClientName(value, t) }))}
                value={client}
                onChange={choose}
              />
              <div className="af-agents-setups" ref={setups} data-testid="connect-setup">
                {setupForms(client, usable).map((form, index) => {
                  // Where Windows needs one per shell, each is named (DI12).
                  const named = form.shell ? `${shown} (${shellName(form.shell, t)})` : shown;
                  return (
                    <div key={form.shell ?? 'one'} className="af-agents-setup">
                      <pre className="af-agents-setup-text" tabIndex={0} role="group" aria-label={t('agentsSetupTextLabel', { client: named })}>
                        <code>{form.text}</code>
                      </pre>
                      <span className="af-agents-setup-actions">
                        <Button aria-label={t('agentsSetupCopyLabel', { client: named })} onClick={() => copy(form.text, named)}>
                          {t('agentsSetupCopy')}
                        </Button>
                        {index === 0 && <HelpTip label={t('agentsSetupAbout', { client: shown })} text={t(SETUP_TIPS[client])} />}
                      </span>
                    </div>
                  );
                })}
              </div>
            </Section>
          </>
        )}
        {server?.temporary && (
          <div className="af-agents-file" data-testid="connect-temporary">
            <Status tone="warning">{t(server.temporary === 'appImage' ? 'agentsSetupAppImage' : 'connectTranslocated')}</Status>
            <HelpTip label={t('agentsSetupTemporaryAbout')} text={t(server.temporary === 'appImage' ? 'agentsSetupAppImageTip' : 'connectTranslocatedTip')} />
          </div>
        )}
        {(server === null || (server && !server.found)) && (
          <div className="af-agents-file">
            <Status tone="error" role="alert" data-testid="connect-missing">
              {t('connectMissing')}
            </Status>
          </div>
        )}
      </main>
      <footer className="af-connect-actions">
        <span role="status" className="af-connect-said" data-testid="connect-said">
          {said && (
            <Status key={said.key} tone={said.failed ? 'error' : 'success'}>
              {said.text}
            </Status>
          )}
        </span>
        <Button
          data-testid="connect-open-web"
          onClick={() => report(shell.openWebApplication(), null, t('connectBrowserUnopened'))}
        >
          {t('connectOpenWeb')}
        </Button>
        <Button variant="primary" data-testid="connect-close" onClick={shell.quit}>
          {t('close')}
        </Button>
      </footer>
    </DatumRoot>
  );
}
