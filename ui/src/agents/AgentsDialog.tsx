// View ▸ Agents (MCP)… (milestone 5, steps 2 to 4; DL5, DL10, WL11, RA17):
// the setting that lets the user's own agents reach the case open here,
// what it means, in the browser the code that pairs the page with the
// agent's af-mcp, the setup of each client, and each client that has
// called with what it may do and its latest requests. Never the case's
// text: the requests are tools, times and codes. A client the user shared
// their pattern library with says so, and the user can stop it there
// (TP15, #900); reading the case stays. A client always allowed to file
// says so, and every client always allowed, whether it has called in this
// run or not, is listed under Always allowed to file, on or off, where the
// user withdraws it: it is asked at its next filing (#1280). When an agent
// may challenge (CR11
// of the challenge round): three choices, each with its (?). How many
// findings an agent files before the user is asked whether it may file
// more (ASVS V2.4.1, #1151): a number, with its (?). On the
// desktop, Save when I accept a proposal (SG9 of the agent save plan),
// beside it, with its (?). For VS Code and Cursor, the link that installs
// af-mcp there, beside the text to copy: opened by the desktop's shell, a
// link the browser follows (#1321). The browser's dialog is in three
// steps (#1465): set up the agent, with af-mcp for the user's system to
// download, Claude Desktop's bundle first, and a link to the release they
// come from; pair, with the code; and the agents that have called. The
// settings are under them.

import { Fragment, useEffect, useId, useRef, useState, type MouseEvent } from 'react';
import { Button, Checkbox, Dialog, DownloadLink, ExternalLink, FieldLabel, HelpTip, QuantityField, RadioGroup, Section, SegmentedControl, Status, type QuantityDef } from '../design';
import { FINDINGS_CAP_MAX, FINDINGS_CAP_MIN } from './agents';
import { AGENT_SYSTEMS, SETUP_CLIENTS, agentFile, agentSystem, browserPlatform, installLink, isInstallClient, releaseAddress, setupForms, type AgentSystem, type InstallClient, type SetupClient, type WindowsShell } from './agentSetup';
import type { LinkProps } from '../shared/openAddress';
import { BUILD } from '../shell/build';
import type { AgentChallenges, AgentClient, AgentFile, AgentServer, AgentTool, AgentTools, Agents, AgentsPairing } from '../core/Core';
import { codeGroups, shownCode } from '../core/webAgents';
import type { MessageKey } from '../i18n/messages';
import { clientName } from './agentNames';
import { AgentToolList, toolHasServer } from './AgentTools';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * The cap on an agent's findings (#1151): a whole number of findings (DATUM refuses a fraction as it is typed), no
 * unit, stepping 1, 10 and 100 (DATUM's step/10, step, step×10).
 */
const FINDINGS_CAP_DEF: QuantityDef = { unit: '', displayDecimals: 0, integer: true, min: FINDINGS_CAP_MIN, max: FINDINGS_CAP_MAX, step: 10, required: true };

function requestText(request: AgentClient['requests'][number], time: (at: number) => string, t: T): string {
  return request.code
    ? t('agentsRequestRefused', { tool: request.tool, time: time(request.at), code: request.code })
    : t('agentsRequest', { tool: request.tool, time: time(request.at) });
}

/** The code's groups in two halves, four groups and the rest, kept on a line each where the dialog is narrow. */
function halves(groups: string[]): string[][] {
  return [groups.slice(0, 4), groups.slice(4)];
}

/**
 * The whole code selected by a click, a double-click or a triple-click, to copy by hand: in more than one text node,
 * Firefox's double-click selects part of it despite `user-select: all` (#920).
 */
function selectWhole(event: MouseEvent<HTMLElement>) {
  getSelection()?.selectAllChildren(event.currentTarget);
}

/**
 * Why the desktop's link did not start, said in the status line: no place for its socket says which (#1204), any
 * other cause its code.
 */
export function failedText(code: string, t: T): string {
  if (code === 'link-socket-too-long') return t('agentsFailedSocketTooLong', { code });
  if (code === 'link-socket-folder') return t('agentsFailedSocketFolder', { code });
  return t('agentsFailed', { code });
}

/** `text` with `code` in it kept on one line, so the code is read, searched and copied whole (#1204). */
function codeKept(text: string, code: string) {
  const at = text.lastIndexOf(code);
  if (!code || at < 0) return text;
  return (
    <>
      {text.slice(0, at)}
      <span className="af-agents-state-code">{code}</span>
      {text.slice(at + code.length)}
    </>
  );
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
    case 'unanswered':
      return t('agentsWebUnanswered');
    case 'differs':
      return t('agentsWebDiffers');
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
    case 'codex':
      return 'Codex';
    case 'vscode':
      return 'VS Code';
    case 'cursor':
      return 'Cursor';
    case 'gemini':
      return 'Gemini CLI';
    case 'other':
      return t('agentsSetupOther');
  }
}

/** A Windows shell by the name it shows: PowerShell is its own, cmd is said in the interface language. */
export function shellName(shell: WindowsShell, t: T): string {
  return shell === 'powershell' ? t('agentsSetupPowerShell') : t('agentsSetupCmd');
}

/** A system by its name, macOS with the one processor af-mcp is built for there. */
export function systemName(system: AgentSystem, t: T): string {
  return system === 'windows' ? 'Windows' : system === 'macos' ? t('agentsSystemMac') : 'Linux';
}

export const SETUP_TIPS: Record<SetupClient, MessageKey> = {
  claudeCode: 'agentsSetupClaudeCodeTip',
  claudeDesktop: 'agentsSetupClaudeDesktopTip',
  codex: 'agentsSetupCodexTip',
  vscode: 'agentsSetupVsCodeTip',
  cursor: 'agentsSetupCursorTip',
  gemini: 'agentsSetupGeminiTip',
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
  onOpenFile,
  tools,
  onFollowInstall,
  onDownload,
  release = BUILD.agents,
  platform,
  releaseLink,
  onWithdrawLibrary,
  onWithdrawAlways,
  challenges = 'whenAsked',
  onChallenges,
  findingsCap,
  onFindingsCap,
  saveOnAccept = false,
  onSaveOnAccept,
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
  /** Copies the pairing code as it is shown: whether it was copied. */
  onCopy: (code: string) => Promise<boolean>;
  /** Copies a client's setup as it is shown, naming the client: whether it was copied. */
  onCopySetup: (text: string, client: string) => Promise<boolean>;
  /** Has the shell open the bundle or the plugin's folder the package carries; the desktop's only (DI11). */
  onOpenFile?: (which: AgentFile) => void;
  /** Connects the AI tools on this computer; the desktop's only (#1619). */
  tools?: AgentTools;
  /** Follows a client's install link, which the system hands to the client: the browser's, where the shell has none (#1321). */
  onFollowInstall?: (link: string, which: InstallClient) => void;
  /** Has the browser download af-mcp or its bundle from the release (#1465); the browser's only. */
  onDownload?: (link: string) => void;
  /** The release af-mcp is downloaded from; empty where the build names none, and the dialog then links the list of releases. */
  release?: string;
  /** What the browser says it runs on; its own by default. */
  platform?: string;
  /** The External link's props for the release af-mcp comes from: the browser's (#1321). */
  releaseLink?: (href: string) => LinkProps;
  /** The user stops sharing their pattern library with a client, by its MCP name. */
  onWithdrawLibrary: (client: string) => void;
  /** The user withdraws Always for this client from a client, by its MCP name (#1280): whether it was withdrawn. */
  onWithdrawAlways: (client: string) => Promise<boolean>;
  /** When an agent may challenge, as the core holds it (CR11). */
  challenges?: AgentChallenges;
  /** Sets it; none where it cannot be set. */
  onChallenges?: (setting: AgentChallenges) => void;
  /** How many findings an agent files before you are asked whether it may file more (#1151), as kept per user. */
  findingsCap?: number;
  /** Sets it; none where it cannot be set. */
  onFindingsCap?: (cap: number) => void;
  /** Save when I accept a proposal (SG9 of the agent save plan), as kept per user. */
  saveOnAccept?: boolean;
  /** Sets it; none in the browser, which does not offer it (question 6). */
  onSaveOnAccept?: (on: boolean) => void;
  onClose: () => void;
}) {
  const [client, setClient] = useState<SetupClient>('claudeCode');
  const capId = useId();
  const capLabelId = useId();
  const refusedId = useId();
  // The last Copy's result, said beside its button as well as in the status
  // line behind the scrim (#1133): of the text it copied, so it goes when
  // that text does (a new code), cleared when another client is chosen, so
  // choosing back does not say it again, and keyed so the same result twice
  // is said twice.
  const [copied, setCopied] = useState<{ text: string; copied: boolean; key: number } | null>(null);
  // The latest press, or choice of client: a copy that settles after a later
  // one (a slow one behind the browser's permission prompt) says nothing.
  const presses = useRef(0);
  const copy = (text: string, run: Promise<boolean>) => {
    presses.current += 1;
    const press = presses.current;
    const settled = (done: boolean) => {
      if (press === presses.current) setCopied((last) => ({ text, copied: done, key: (last?.key ?? 0) + 1 }));
    };
    void run.then(settled, () => settled(false));
  };
  /** Beside a Copy: its result, once it has one for `text`. A live region from the start, so it is said. */
  const copiedNote = (text: string, said: string, testId: string) => (
    <span className="af-agents-copied" role="status" data-testid={testId}>
      {copied?.text === text && (
        <Status key={copied.key} tone={copied.copied ? 'success' : 'error'} data-copied={copied.copied}>
          {copied.copied ? said : t('packetCopyFailed')}
        </Status>
      )}
    </span>
  );
  // What a withdrawal came to, said in a hidden polite region of the dialog's
  // own, as the status bar behind the scrim may not be heard (#1133); keyed,
  // so the same words twice are said twice. One refused is said beside its
  // button instead, which stays.
  const [said, setSaid] = useState<{ text: string; key: number } | null>(null);
  /** Whether the pairing's (?) has focus, and which it last was: no af-mcp answered, or one of another version. */
  const [tipFocused, setTipFocused] = useState(false);
  const [lastTip, setLastTip] = useState<'unanswered' | 'differs'>('unanswered');
  const [notWithdrawn, setNotWithdrawn] = useState<{ client: string; key: number } | null>(null);
  // Where focus goes once a pressed button is gone with what it withdrew:
  // Stop sharing the pattern library, to the client's name; Ask before
  // filing, to the entry now in its place in Always allowed to file, the one
  // before, or the clients' heading once none is left (#1280).
  const names = useRef(new Map<string, HTMLElement>());
  const alwaysButtons = useRef<(HTMLButtonElement | null)[]>([]);
  const clientsHeading = useRef<HTMLHeadingElement>(null);
  const [focusNext, setFocusNext] = useState<{ client: string } | { always: number } | null>(null);
  const alwaysCount = agents.always.length;
  useEffect(() => {
    if (!focusNext) return;
    if ('client' in focusNext) {
      names.current.get(focusNext.client)?.focus();
    } else {
      const buttons = alwaysButtons.current.slice(0, alwaysCount);
      (buttons[focusNext.always] ?? buttons[focusNext.always - 1] ?? clientsHeading.current)?.focus();
    }
    setFocusNext(null);
  }, [agents, focusNext, alwaysCount]);
  /** A client by the name the dialog shows it by: its title once it has called in this run. */
  const shownName = (name: string) => clientName(agents.clients.find((each) => each.name === name)?.title ?? name, t);
  const withdrawAlways = (name: string, index: number) => {
    const shown = shownName(name);
    const refused = () => setNotWithdrawn((last) => ({ client: name, key: (last?.key ?? 0) + 1 }));
    setNotWithdrawn(null);
    void onWithdrawAlways(name).then((withdrawn) => {
      if (!withdrawn) return refused();
      setSaid((last) => ({ text: t('agentsAlwaysStopped', { client: shown }), key: (last?.key ?? 0) + 1 }));
      setFocusNext({ always: index });
    }, refused);
  };
  // The tools the desktop connects itself, where it has an af-mcp whose place lasts (DI10); the text to copy is then
  // under Set up by hand, closed until it is asked for.
  const connects = !web && tools && onOpenFile && server?.found && !server.temporary ? { tools, server, onOpenFile } : null;
  const [found, setFound] = useState<AgentTool[]>([]);
  const [byHand, setByHand] = useState(false);
  const [focusText, setFocusText] = useState(false);
  const setupBox = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!focusText || !byHand) return;
    setupBox.current?.querySelector<HTMLElement>('[data-testid="agents-setup-text"]')?.focus();
    setFocusText(false);
  }, [focusText, byHand, client]);
  const forms = setupForms(client, server);
  const clientShown = setupClientName(client, t);
  // A place that does not last gives no path to copy (DI10); the bundle is
  // still offered, as Claude Desktop installs its own copy of it, the
  // plugin not, as Claude Code adds its marketplace by its path (DI11).
  // Claude Desktop runs on Windows and macOS alone.
  const temporary = server?.temporary ?? null;
  // Neither where the tool has our server already: it would run two (#1465).
  const file: AgentFile | null = !onOpenFile || (connects && toolHasServer(found.find((each) => each.tool === client)))
    ? null
    : client === 'claudeDesktop' && server?.bundle && server.os !== 'linux'
      ? 'bundle'
      : client === 'claudeCode' && server?.plugin && !temporary
        ? 'plugin'
        : null;
  // The link that installs af-mcp in VS Code or Cursor (#1321): the desktop's shell opens it, built from its own
  // af-mcp's path, so the desktop offers it only where it says where af-mcp is; the browser follows it.
  // Where the desktop lists the tools, the link is in that list.
  const install = !connects && isInstallClient(client) && ((onOpenFile && server) || (!onOpenFile && onFollowInstall)) ? installLink(client, server) : null;
  const releasePage = releaseAddress({ agents: release });
  // af-mcp for the user's system, by the browser's word; asked only where it says another (#1465).
  const [ownSystem] = useState(() => agentSystem(platform ?? browserPlatform()));
  const [chosenSystem, setChosenSystem] = useState<AgentSystem>('windows');
  const system = ownSystem ?? chosenSystem;
  const bundle = web && client === 'claudeDesktop' ? agentFile('bundle', system, release) : null;
  const download = web && onDownload ? (bundle ?? agentFile('program', system, release)) : null;
  // Assurance Forge Connect sets the tools up itself (#1621); the rest is then under Manual setup.
  const connectFile = web && onDownload ? agentFile('connect', system, release) : null;
  const pairing = agents.on ? (agents.pairing ?? null) : null;
  const tipNow = pairing?.state === 'unanswered' || pairing?.state === 'differs' ? pairing.state : null;
  if (tipNow && tipNow !== lastTip) setLastTip(tipNow);
  const pairTip = tipNow ?? (tipFocused ? lastTip : null);
  // The checkbox says on or off; the line says only what it does not: a
  // link that failed, or the browser's pairing (DAg3 of docs/roadmap/ui-text.md).
  const state = !agents.on ? '' : agents.failed ? failedText(agents.failed, t) : pairing ? pairingText(pairing, t) : '';
  // The settings: when an agent may challenge, the cap on findings, and saving on accept.
  const settings = (
    <>
      {/* When an agent may challenge (CR11): what each means behind its (?). */}
      {onChallenges && (
        <div className="af-agents-challenges" data-testid="agents-challenges">
          <RadioGroup<AgentChallenges>
            legend={t('agentsChallenges')}
            showLegend
            value={challenges}
            onChange={onChallenges}
            choices={[
              { value: 'whenAsked', label: t('agentsChallengesWhenAsked'), toggletip: <HelpTip label={t('agentsChallengesWhenAskedAbout')} text={t('agentsChallengesWhenAskedTip')} data-testid="agents-challenges-tip-whenAsked" /> },
              { value: 'whileBuilding', label: t('agentsChallengesWhileBuilding'), toggletip: <HelpTip label={t('agentsChallengesWhileBuildingAbout')} text={t('agentsChallengesWhileBuildingTip')} data-testid="agents-challenges-tip-whileBuilding" /> },
              { value: 'never', label: t('agentsChallengesNever'), toggletip: <HelpTip label={t('agentsChallengesNeverAbout')} text={t('agentsChallengesNeverTip')} data-testid="agents-challenges-tip-never" /> },
            ]}
          />
        </div>
      )}
      {/* How many findings before you are asked (#1151): a number, what it does behind its (?). DATUM's QuantityField has
          no toggletip, so DATUM's FieldLabel above it carries the (?) and names the field by aria-labelledby, which wins
          over the field's own hidden label: one name. An Escape that puts the field's text back leaves the dialog open
          (DATUM 0.4.0-rc.11, lasrod/datum-ui#171). */}
      {onFindingsCap && findingsCap !== undefined && (
        <div className="datum-field af-agents-findings-cap" data-testid="agents-findings-cap">
          <FieldLabel
            htmlFor={capId}
            labelId={capLabelId}
            toggletip={<HelpTip label={t('agentsFindingsCapAbout')} text={t('agentsFindingsCapTip')} data-testid="agents-findings-cap-tip" />}
          >
            {t('agentsFindingsCap')}
          </FieldLabel>
          <QuantityField
            id={capId}
            label={t('agentsFindingsCap')}
            hideLabel
            def={FINDINGS_CAP_DEF}
            value={findingsCap}
            // One commit per Enter or blur, not one per arrow step.
            commitSteps={false}
            onCommit={(value) => {
              // Refused in words should an empty entry ever reach here.
              if (value === null) return t('agentsFindingsCapRequired');
              onFindingsCap(value);
            }}
            // A fraction ('integer'), a number out of bounds and anything else not a number all have one answer.
            describeProblem={(problem) =>
              problem.code === 'owner'
                ? problem.message
                : problem.code === 'required'
                  ? t('agentsFindingsCapRequired')
                  : t('agentsFindingsCapRange', { min: FINDINGS_CAP_MIN, max: FINDINGS_CAP_MAX })
            }
            errorLabel={t('severityError')}
            inputProps={{ 'data-testid': 'agents-findings-cap-input', 'aria-labelledby': capLabelId }}
          />
        </div>
      )}
      {/* Save when I accept a proposal (SG9 of the agent save plan): what it does behind its (?). */}
      {onSaveOnAccept && (
        <Checkbox
          label={t('agentsSaveOnAccept')}
          toggletip={<HelpTip label={t('agentsSaveOnAcceptAbout')} text={t('agentsSaveOnAcceptTip')} data-testid="agents-save-on-accept-tip" />}
          checked={saveOnAccept}
          data-testid="agents-save-on-accept"
          onChange={(event) => onSaveOnAccept(event.target.checked)}
        />
      )}
    </>
  );
  /** A link that has the browser download `href`. */
  const downloads = (href: string, follow: (link: string) => void) => ({
    href,
    fileName: href.slice(href.lastIndexOf('/') + 1),
    onClick: (event: MouseEvent) => {
      // A plain press goes through a new browsing context, as an install link does: followed here, it
      // would ask to leave the page while the case has unsaved changes. Any other is the browser's.
      if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      follow(href);
      copy(href, Promise.resolve(true));
    },
  });
  const systemAsked = ownSystem === null && (
    <SegmentedControl<AgentSystem>
      legend={t('agentsSystem')}
      name="agents-system"
      options={AGENT_SYSTEMS.map((value) => ({ value, label: systemName(value, t) }))}
      value={system}
      onChange={setChosenSystem}
    />
  );
  // The text to copy for each client (RA17): what Copy gives is what is shown.
  const copies = (
    <>
      <SegmentedControl<SetupClient>
        legend={t('agentsSetupClient')}
        name="agents-setup-client"
        options={SETUP_CLIENTS.map((value) => ({ value, label: setupClientName(value, t) }))}
        value={client}
        onChange={(chosen) => {
          setClient(chosen);
          presses.current += 1;
          setCopied(null);
        }}
      />
      <div className="af-agents-setups" data-testid="agents-setup" data-client={client} ref={setupBox}>
        {/* The file the user starts with, before the text that names it (#1465). */}
        {download && onDownload && (
          <div data-testid="agents-download" data-kind={bundle ? 'bundle' : 'program'}>
            {!connectFile && systemAsked}
            {bundle && <p className="datum-meta">{t('agentsBundleChoice')}</p>}
            <p className="af-agents-file">
              <DownloadLink {...downloads(download, onDownload)} data-testid="agents-download-file">
                {t(bundle ? 'agentsBundleDownload' : 'agentsProgramDownload', { system: systemName(system, t) })}
              </DownloadLink>
              <HelpTip
                label={t(bundle ? 'agentsBundleAbout' : 'agentsProgramDownloadAbout')}
                text={t(bundle ? 'agentsBundleDownloadTip' : system === 'windows' ? 'agentsProgramDownloadTip' : 'agentsProgramDownloadPosixTip')}
                data-testid="agents-download-tip"
              />
              {copiedNote(download, t('agentsDownloadAsked'), 'agents-download-asked')}
            </p>
          </div>
        )}
        {forms.map((form, index) => {
          // Where Windows needs one per shell, each is named, and its Copy says which (DI12).
          const named = form.shell ? `${clientShown} (${shellName(form.shell, t)})` : clientShown;
          return (
            <div key={form.shell ?? 'one'} className="af-agents-setup-form" data-shell={form.shell}>
              {form.shell && (
                <span className="datum-meta" data-testid="agents-setup-shell">
                  {shellName(form.shell, t)}
                </span>
              )}
              <div className="af-agents-setup">
                {/* A long path scrolls sideways: a Tab stop, named, so the keyboard can scroll it (#1140).
                    DATUM has a CodeBlock since 0.4.0, not used here yet. */}
                <pre
                  className="af-agents-setup-text"
                  data-testid="agents-setup-text"
                  tabIndex={0}
                  role="group"
                  aria-label={t('agentsSetupTextLabel', { client: named })}
                >
                  <code>{form.text}</code>
                </pre>
                <span className="af-agents-setup-actions">
                  <Button
                    data-testid="agents-setup-copy"
                    aria-label={t('agentsSetupCopyLabel', { client: named })}
                    onClick={() => copy(form.text, onCopySetup(form.text, named))}
                  >
                    {t('agentsSetupCopy')}
                  </Button>
                  {index === 0 && (
                    <HelpTip label={t('agentsSetupAbout', { client: clientShown })} text={t(bundle ? 'agentsSetupClaudeDesktopWebTip' : SETUP_TIPS[client])} data-testid="agents-setup-tip" />
                  )}
                </span>
              </div>
              {copiedNote(form.text, t('agentsSetupCopied', { client: named }), 'agents-setup-copied')}
            </div>
          );
        })}
        {/* af-mcp inside an AppImage's mount or a translocated application: no path to copy (DI10). */}
        {temporary && (
          <p className="af-agents-file" data-testid="agents-setup-temporary" data-temporary={temporary}>
            <span className="datum-meta" role="status">
              {t(temporary === 'appImage' ? 'agentsSetupAppImage' : 'agentsSetupTranslocated')}
            </span>
            <HelpTip
              label={t('agentsSetupTemporaryAbout')}
              text={t(temporary === 'appImage' ? 'agentsSetupAppImageTip' : 'agentsSetupTranslocatedTip')}
              data-testid="agents-setup-temporary-tip"
            />
          </p>
        )}
        {/* The bundle and the plugin the desktop package carries, opened by the shell (DI11). */}
        {file && onOpenFile && (
          <p className="af-agents-file" data-testid="agents-file" data-file={file}>
            <Button data-testid="agents-open-file" onClick={() => onOpenFile(file)}>
              {t(file === 'bundle' ? 'agentsBundleOpen' : 'agentsPluginShow')}
            </Button>
            <HelpTip
              label={t(file === 'bundle' ? 'agentsBundleAbout' : 'agentsPluginAbout')}
              text={t(file === 'bundle' ? (connects ? 'agentsBundleOrConnectTip' : 'agentsBundleTip') : 'agentsPluginTip')}
              data-testid="agents-file-tip"
            />
          </p>
        )}
        {/* The link that installs af-mcp in VS Code or Cursor (#1321): one button in both shells. The desktop's shell
            opens the link, the page naming only the client; the browser follows it, and the system hands it to the
            client. */}
        {install && isInstallClient(client) && (
          <p className="af-agents-file" data-testid="agents-install" data-client={client}>
            <Button
              data-testid="agents-install-open"
              data-link={onOpenFile ? undefined : install}
              onClick={() => (onOpenFile ? onOpenFile(client) : onFollowInstall?.(install, client))}
            >
              {t('agentsInstall', { client: clientShown })}
            </Button>
            <HelpTip
              label={t('agentsInstallAbout', { client: clientShown })}
              text={t(web ? 'agentsInstallWebTip' : 'agentsInstallTip', { client: clientShown })}
              data-testid="agents-install-tip"
            />
          </p>
        )}
      </div>
    </>
  );
  // The setup of each client.
  const setup = (
    <>
      {/* The (?) beside the heading, so it is not part of its name. */}
      <div className="af-heading-tip">
        <h3>{t('agentsSetup')}</h3>
        {web && <HelpTip label={t('agentsSetupWebAbout')} text={t(download ? 'agentsSetupWebTip' : 'agentsSetupWebNamedTip')} data-testid="agents-setup-web-tip" />}
        {connects && <HelpTip label={t('agentToolsAbout')} text={t('agentToolsTip')} data-testid="agent-tools-tip" />}
        {/* The release af-mcp comes from, for each system and processor (#1321): a new tab, the case kept. */}
        {web && releaseLink && (
          <ExternalLink href={releasePage} className="af-agents-release" data-testid="agents-setup-release" {...releaseLink(releasePage)}>
            {release ? t('agentsSetupWebReleaseOf', { version: release }) : t('agentsSetupWebRelease')}
          </ExternalLink>
        )}
      </div>
      {connects ? (
        <>
          <AgentToolList
            {...connects}
            t={t}
            onTools={setFound}
            onByHand={(tool) => {
              setClient(tool);
              setByHand(true);
              setFocusText(true);
            }}
          />
          <Section title={t('agentToolsByHand')} level={4} open={byHand} onOpenChange={setByHand} className="af-agents-by-hand" data-testid="agents-by-hand">
            {copies}
          </Section>
        </>
      ) : connectFile && onDownload ? (
        <>
          {systemAsked}
          <p className="af-agents-file" data-testid="agents-connect">
            <DownloadLink {...downloads(connectFile, onDownload)} data-testid="agents-connect-file">
              {t('agentsConnectDownload', { system: systemName(system, t) })}
            </DownloadLink>
            <HelpTip label={t('agentsConnectAbout')} text={t('agentsConnectTip')} data-testid="agents-connect-tip" />
            {copiedNote(connectFile, t('agentsDownloadAsked'), 'agents-connect-asked')}
          </p>
          <Section title={t('agentToolsByHand')} level={4} open={byHand} onOpenChange={setByHand} className="af-agents-by-hand" data-testid="agents-by-hand">
            {copies}
          </Section>
        </>
      ) : (
        copies
      )}
      {/* The desktop that cannot find af-mcp beside it, or could not say where it is. */}
      {!web && !server?.found && (
        <p className="datum-meta" role="status" data-testid="agents-setup-missing">
          {t('agentsSetupMissing')}
        </p>
      )}
    </>
  );
  // The agents that have called, and those always allowed to file.
  const called = (
    <>
      <h3 ref={clientsHeading} tabIndex={-1}>
        {t('agentsClients')}
      </h3>
      {agents.clients.length === 0 ? (
        <p className="datum-meta" data-testid="agents-none">
          {t('agentsNone')}
        </p>
      ) : (
        <ul className="af-agents-clients" data-testid="agents-clients">
          {agents.clients.map((client) => {
            const shown = clientName(client.title ?? client.name, t);
            const always = agents.always.includes(client.name);
            return (
              <li key={client.name} data-testid="agents-client" data-client={client.name}>
                {/* Takes focus when Stop sharing the pattern library goes with what it withdrew. */}
                <strong
                  tabIndex={-1}
                  ref={(name) => {
                    if (name) names.current.set(client.name, name);
                    else names.current.delete(client.name);
                  }}
                >
                  {shown}
                </strong>{' '}
                <span className="datum-meta">
                  {t(client.reads ? 'agentsReads' : 'agentsReadsNot')}
                  {/* One always allowed to file that may not read cannot file now: said by the reading, as the list below says it is always allowed. */}
                  {(client.reads || !always) && ' · '}
                  {client.files && always ? (
                    <span data-testid="agents-client-always">{t('agentsFilesAlways')}</span>
                  ) : (
                    (client.reads || !always) && t(client.files ? 'agentsFiles' : 'agentsFilesNot')
                  )}
                  {client.saves && ` · ${t('agentsSaves')}`}
                  {client.citedFiles && ` · ${t('agentsCited')}`}
                  {client.library && <span data-testid="agents-client-library"> · {t('agentsLibrary')}</span>}
                </span>
                {client.library && (
                  <>
                    {' '}
                    <Button
                      data-testid="agents-client-library-stop"
                      aria-label={t('agentsLibraryStopLabel', { client: shown })}
                      onClick={() => {
                        onWithdrawLibrary(client.name);
                        setFocusNext({ client: client.name });
                      }}
                    >
                      {t('agentsLibraryStop')}
                    </Button>
                  </>
                )}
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
            );
          })}
        </ul>
      )}
      {/* Every client always allowed to file, whether it has called in this run or not, on or off: withdrawn here, with
          no confirmation, as it is only asked again (#1280). */}
      {agents.always.length > 0 && (
        <>
          <h3>{t('agentsAlwaysClients')}</h3>
          <ul className="af-agents-clients af-agents-always" data-testid="agents-always">
            {agents.always.map((name, index) => {
              const shown = shownName(name);
              const refused = notWithdrawn?.client === name;
              return (
                <li key={name} data-testid="agents-always-client" data-client={name}>
                  <strong>{shown}</strong>
                  <Button
                    data-testid="agents-client-always-stop"
                    aria-label={t('agentsAlwaysStopLabel', { client: shown })}
                    aria-describedby={refused ? `${refusedId}-${index}` : undefined}
                    ref={(button) => {
                      alwaysButtons.current[index] = button;
                    }}
                    onClick={() => withdrawAlways(name, index)}
                  >
                    {t('agentsAlwaysStop')}
                  </Button>
                  <span id={`${refusedId}-${index}`} role="status" data-testid="agents-always-refused">
                    {refused && notWithdrawn && (
                      <Status key={notWithdrawn.key} tone="error">
                        {t('agentsAlwaysNotStopped', { client: shown })}
                      </Status>
                    )}
                  </span>
                </li>
              );
            })}
          </ul>
        </>
      )}
    </>
  );
  // What the checkbox does not say.
  const stateLine = (
    <>
      <p className="datum-meta" role="status" data-testid="agents-state" data-pairing={pairing?.state}>
        {agents.on && agents.failed ? codeKept(state, agents.failed) : state}
      </p>
    </>
  );
  const pairingLine = pairing && (
        <p className="af-agents-pairing" data-testid="agents-pairing">
          <span>
            {t('agentsPairing')}
            <HelpTip label={t('agentsPairingAbout')} text={t('agentsPairingTip')} data-testid="agents-pairing-tip" />
          </span>{' '}
          <code
            className="af-agents-code"
            data-testid="agents-pairing-code"
            onMouseUp={selectWhole}
            onDoubleClick={selectWhole}
          >
            {/* Each group whole with its dash, in two halves of four groups and three: a narrow dialog breaks
                the code only after a dash, and between the halves first (#920). */}
            {halves(codeGroups(pairing.code)).map((half, h) => (
              <Fragment key={h}>
                {h > 0 && <wbr />}
                <span className="af-agents-code-half">
                  {half.map((group, at) => (
                    <Fragment key={at}>
                      {at > 0 && <wbr />}
                      <span className="af-agents-code-group">{group}</span>
                    </Fragment>
                  ))}
                </span>
              </Fragment>
            ))}
          </code>{' '}
          {/* Named for what it copies, apart from the setup's Copy (#1121). */}
          <Button
            data-testid="agents-pairing-copy"
            aria-label={t('agentsPairingCopyLabel')}
            onClick={() => copy(shownCode(pairing.code), onCopy(shownCode(pairing.code)))}
          >
            {t('agentsPairingCopy')}
          </Button>
          {copiedNote(shownCode(pairing.code), t('agentsPairingCopied'), 'agents-pairing-copied')}
        </p>
  );
  // The browser's code, kept in its place while agents are off, so nothing moves as they are turned on (#1465).
  const pair = (
    <>
      {pairingLine}
      {!pairing && (
        <p className="af-agents-pairing" data-testid="agents-pairing-off">
          <span>{t('agentsPairing')}</span> <span aria-hidden="true">—</span>{' '}
          <Button aria-label={t('agentsPairingCopyLabel')} unavailable reason={t('agentsPairingOff', { setting: t('agentsOn') })}>
            {t('agentsPairingCopy')}
          </Button>
          {/* The line Copy's result takes once there is a code. */}
          <span className="af-agents-copied">
            {!agents.on && t('agentsPairingOff', { setting: t('agentsOn') })}
          </span>
        </p>
      )}
      <div className="af-heading-tip af-agents-pair-state">
        {stateLine}
        {/* Kept while it has focus: an agent that answers then would take it away, and focus would land on
            the checkbox, where the next Space turns agents off and ends the code (#1465). */}
        {pairing && pairTip && (
          <span
            onFocus={() => setTipFocused(true)}
            onBlur={(event) => {
              // Not when only the window lost focus: the button has it still.
              if (!event.currentTarget.contains(document.activeElement)) setTipFocused(false);
            }}
          >
            <HelpTip
              label={t(pairTip === 'differs' ? 'agentsWebDiffersAbout' : 'agentsWebUnansweredAbout')}
              text={t(pairTip !== 'differs' ? 'agentsWebUnansweredTip' : connectFile ? 'agentsWebDiffersConnectTip' : 'agentsWebDiffersTip')}
              data-testid={`agents-${pairTip}-tip`}
            />
          </span>
        )}
      </div>
    </>
  );
  return (
    <Dialog
      title={t('agentsTitle')}
      open
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      // Controls, a code, status lines and lists: no sentence says more than the title, and it is described by
      // nothing, as a dialog without a description is (#1139).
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
      {web ? (
        <>
          <ol className="af-agents-steps" data-testid="agents-steps">
            <li>{setup}</li>
            <li>
              <h3>{t('agentsPairStep')}</h3>
              {pair}
            </li>
            <li>{called}</li>
          </ol>
          <h3>{t('agentsSettings')}</h3>
          {settings}
        </>
      ) : (
        <>
          {pairingLine}
          {stateLine}
          {setup}
          {called}
          <h3>{t('agentsSettings')}</h3>
          {settings}
        </>
      )}
      <span className="datum-visually-hidden" role="status" data-testid="agents-said">
        {said && <span key={said.key}>{said.text}</span>}
      </span>
    </Dialog>
  );
}
