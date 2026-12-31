// Agents over MCP as the page holds them (milestone 5): whether they are on and
// what they may do, handed to the shell and kept per user; the questions they
// ask; and what they filed that the user has not been to see (DL5 to DL10).

import { useEffect, useRef, useState } from 'react';
import { clientName } from './agentNames';
import { unsettledNews, withNews, type AgentNews } from './agentNotice';
import { agentsKeptChanged, loadAgents, loadFindingsCap, saveAgents, saveFindingsCap } from './agents';
import type { AgentAnswer, AgentFiled, AgentSaved, Agents, AgentServer, Core, OutlineRow, Review } from '../core/Core';
import type { Language, MessageKey } from '../i18n/messages';
import type { CaseDocument } from '../document/useDocument';
import type { DocumentState } from '../document/documentState';
import { itemKey } from '../review/ReviewPanel';
import { nodeChecks, type NodeChecked } from '../review/reviewRequest';
import { elementName } from '../i18n/problems';
import { statusWords } from '../shell/statusWords';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * An agent's round of checks on a node, from its first filing: the latest
 * filing when it found nothing, else null; and when each pass was last filed
 * before it, on a node that was checked already, which the round goes through
 * again.
 */
interface CheckRound {
  mark: AgentFiled | null;
  before: ReadonlyMap<string | null, number> | null;
}

/** When each pass of a node's check was last filed: marked, assessed, a finding filed in it, or one cited or said no longer to apply. */
function lastFiled(checked: NodeChecked): Map<string | null, number> {
  const last = new Map<string | null, number>();
  const filed = (pass: string | null, at: number) => last.set(pass, Math.max(last.get(pass) ?? at, at));
  for (const mark of [...checked.marks, ...checked.assessments]) filed(mark.pass, mark.at);
  for (const finding of checked.findings) {
    filed(finding.pass, finding.filedAt);
    for (const said of [finding.stillApplies, finding.noLongerApplies]) if (said) filed(finding.pass, said.at);
  }
  return last;
}

const checkedBefore = (checked: NodeChecked | undefined) => (checked?.check === 'checked' ? lastFiled(checked) : null);

/** Whether every check of the round's node is in: all of them filed again, where it was checked before. */
function roundDone(round: CheckRound, checked: NodeChecked | undefined): boolean {
  if (checked?.check !== 'checked') return false;
  const now = lastFiled(checked);
  return [...(round.before ?? [])].every(([pass, at]) => (now.get(pass) ?? -Infinity) > at);
}

/** How long a message stands in the status line before another may take its place, in milliseconds: time to read it (#1922). */
const READ_FOR = 5000;

export function useAgents(
  core: Core | null,
  { opened, state, review, outline, described, passesOf, language, t, doc }: { opened: number; state: DocumentState; review: Review | null; outline: readonly OutlineRow[]; described: ReadonlyMap<string, string>; passesOf: (profile: string) => readonly string[] | null; language: Language; t: T; doc: Pick<CaseDocument, 'say' | 'sayNews' | 'agentSaved' | 'reviewChanged' | 'opening'> },
) {
  // Agents over MCP (milestone 5, step 2): the setting the page keeps,
  // handed to the shell; the questions; what an agent filed (DL5 to DL10).
  const [agents, setAgents] = useState<Agents | null>(null);
  // The shell's link could not be handed the setting at the start (#1464): the agents button says so.
  const [handOverFailed, setHandOverFailed] = useState(false);
  // Kept off, though asked on: the link did not take the user's limit on findings (#1922). The agents button and the dialog say so.
  const [capFailed, drawCapFailed] = useState(false);
  const capFailedNow = useRef(false);
  const setCapFailed = (failed: boolean) => {
    capFailedNow.current = failed;
    drawCapFailed(failed);
  };
  // That they were kept off is still to be said in the status line: until it
  // has stood there long enough to be read (#1922).
  const owed = useRef(false);
  const stateNow = useRef(state);
  stateNow.current = state;
  const opening = doc.opening !== null;
  useEffect(() => {
    if (!owed.current || !capFailed || opening) return;
    if (state.kind === 'starting') return;
    const say = () => doc.say({ kind: 'agentsKeptOff' });
    // Nothing is said: it comes at once. An open's message, or another, is
    // read first; an error, and an edit with its Undo, are left.
    if (state.kind === 'empty') return say();
    const shown = state.kind === 'agentsKeptOff';
    if (!shown && (state.made !== undefined || statusWords(state, t, language).tone === 'error')) return;
    const read = window.setTimeout(() => {
      if (shown) owed.current = false;
      else say();
    }, READ_FOR);
    return () => window.clearTimeout(read);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `doc.say` is the state's own setter; the words matter only as each message comes.
  }, [state, opening, capFailed]);
  /** Whether the link has the number kept: handed over at the start, or again as agents are turned on. */
  const capHeld = useRef(false);
  const handCap = async (link: NonNullable<Core['agents']>) => {
    capHeld.current = await link.setFindingsCap(loadFindingsCap()).then(
      () => true,
      () => false,
    );
    return capHeld.current;
  };
  const [shown, setShown] = useState(false);
  const [server, setServer] = useState<AgentServer | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const agentFiled = useRef<(what: AgentFiled) => void>(() => undefined);
  const agentSaved = useRef<(what: AgentSaved) => void>(() => undefined);
  // What an agent filed that the user has not been to see: the notice asks
  // whether to show it (DL8). Another file, a report opened in place of the
  // review or a recovery copy restored starts with none: their ids are
  // another review's.
  const [news, setNews] = useState<AgentNews[]>([]);
  // What an agent filed that the user has not chosen in the Review tab yet:
  // its row is marked new there.
  const [unseen, setUnseen] = useState<ReadonlySet<string>>(new Set());
  useEffect(() => {
    setNews([]);
    setUnseen(new Set());
  }, [opened]);
  useEffect(() => {
    // A recovery copy restored over the same diagram says findingsRestored.
    if (state.kind !== 'reviewOpened' && state.kind !== 'restored' && state.kind !== 'findingsRestored') return;
    setNews([]);
    setUnseen(new Set());
  }, [state]);
  // What the user has dealt with otherwise goes for good: reopened later, it
  // is not news from the agent again.
  useEffect(() => {
    setNews((before) => {
      const next = unsettledNews(before, review);
      return next.length === before.length ? before : next;
    });
  }, [review]);
  // The setting kept, handed to the shell as the page starts: what the user
  // changes after waits for it, so the hand-over cannot undo the change.
  const handedOver = useRef<Promise<unknown>>(Promise.resolve());
  /**
   * `step` asked of the agents' link once what was asked of it before has answered, and what is asked after held until
   * it has: a withdrawal of Always and the setting handed over again are never crossed, so neither undoes the other
   * (#1280).
   */
  const inTurn = <T,>(step: () => Promise<T>): Promise<T> => {
    const run = handedOver.current.then(step);
    handedOver.current = run.catch(() => undefined);
    return run;
  };
  // An agent's save (SG6 of the agent save plan): said in the status
  // line, and the save state read again, as the user's own Save does.
  agentSaved.current = (what) => {
    doc.agentSaved({ kind: 'agentSaved', client: clientName(what.client, t), case: what.case, review: what.review });
  };
  const named = (id: string) => {
    const row = outline.find((candidate) => candidate.id === id);
    return row ? elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language) : (described.get(id) ?? id);
  };
  const say = (what: AgentFiled, nodes: readonly string[] = what.node ? [what.node] : []) =>
    doc.sayNews({ kind: 'agentFiled', client: clientName(what.client, t), what: what.kind, id: what.id ?? '', node: nodes.map(named).join(t('listSeparator')) });
  // A node has several checks, and each that finds nothing is a mark: the
  // status line, a live region, says the node once, when the review read
  // again has its last check (#1506). A finding is said as it is filed, and
  // where it is the last check, stands for them all.
  const rounds = useRef(new Map<string, CheckRound>());
  useEffect(() => rounds.current.clear(), [opened]);
  useEffect(() => {
    if (rounds.current.size === 0) return;
    const checks = nodeChecks(review, passesOf);
    const done = new Map<string, { what: AgentFiled; nodes: string[] }>();
    for (const [node, round] of [...rounds.current]) {
      if (!roundDone(round, checks.get(node))) continue;
      rounds.current.delete(node);
      if (!round.mark) continue;
      const same = done.get(round.mark.client);
      if (same) same.nodes.push(node);
      else done.set(round.mark.client, { what: round.mark, nodes: [node] });
    }
    for (const { what, nodes } of done.values()) say(what, nodes);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- said when the review or the catalogue changes, never for a new `say`
  }, [review, passesOf]);
  agentFiled.current = (what) => {
    doc.reviewChanged();
    const checks = what.kind === 'mark' || what.kind === 'assessment';
    if (what.node && (checks || what.kind === 'finding' || what.kind === 'citation' || what.kind === 'noLongerApplies')) {
      const mark = checks ? what : null;
      const round = rounds.current.get(what.node);
      if (round) round.mark = mark;
      else rounds.current.set(what.node, { mark, before: checkedBefore(nodeChecks(review, passesOf).get(what.node)) });
    }
    if (!checks) say(what);
    setNews((before) => withNews(before, { client: what.client, kind: what.kind, id: what.id ?? null, node: what.node ?? null }));
    if ((what.kind === 'finding' || what.kind === 'proposal') && what.id) {
      const key = itemKey(what.kind, what.id);
      setUnseen((before) => new Set([...before, key]));
    }
  };
  useEffect(() => {
    const link = core?.agents;
    if (!link) {
      setAgents(null);
      return;
    }
    let live = true;
    let stop: (() => void) | null = null;
    const kept = loadAgents();
    // Listening first: a question an agent asks as the link starts is heard.
    // The cap on an agent's findings goes first (#1151): no finding is
    // counted against another before the link is on. Not taken, the link
    // stays off: on, it would count against the core's own number (#1922).
    // What is kept stays on, so the next start tries again.
    const handOver = async () => {
      const capped = await handCap(link);
      try {
        const state = await link.set(kept.on && capped, kept.always);
        if (!live) return;
        setAgents(state);
        if (kept.on && !capped) {
          owed.current = true;
          setCapFailed(true);
        }
      } catch {
        // The agents button says so, rather than starting for ever (#1464).
        if (live) setHandOverFailed(true);
      }
    };
    handedOver.current = link
      .listen(
        () => {
          link.state().then(
            (state) => {
              if (live) setAgents(state);
            },
            () => undefined,
          );
        },
        (what) => agentFiled.current(what),
        (what) => agentSaved.current(what),
      )
      .then(
        (unlisten) => {
          if (live) stop = unlisten;
          else unlisten();
        },
        () => undefined,
      )
      .then(handOver);
    // Always withdrawn in another tab of this origin is withdrawn here too, at
    // once, filing on the case open with it; one given there is not taken up
    // here, which would widen what this tab's user allowed (#1280).
    const keptElsewhere = (event: StorageEvent) => {
      if (!agentsKeptChanged(event)) return;
      const kept = loadAgents().always;
      inTurn(async () => {
        const now = await link.state();
        for (const name of now.always) if (!kept.includes(name)) await link.withdrawAlways(name);
        return link.state();
      }).then(
        (state) => {
          if (live) setAgents(state);
        },
        () => undefined,
      );
    };
    window.addEventListener('storage', keptElsewhere);
    return () => {
      live = false;
      stop?.();
      window.removeEventListener('storage', keptElsewhere);
    };
  }, [core]);
  // Who called lately is said for two minutes: the clock moves it on.
  useEffect(() => {
    if (!agents?.on) return;
    const tick = window.setInterval(() => setNow(Date.now()), 15_000);
    return () => window.clearInterval(tick);
  }, [agents?.on]);
  useEffect(() => {
    setNow(Date.now());
  }, [agents]);
  const setOn = (on: boolean, then?: (state: Agents | null) => void) => {
    const link = core?.agents;
    if (!link) return;
    setCapFailed(false);
    // Kept only once the shell has it: the box and what is kept agree. With
    // the clients always allowed as the shell holds them now, not as they
    // were shown: one withdrawn just before is not given back (#1280). Never
    // on without the user's limit on findings (#1922): null, that was not taken.
    inTurn(async () => {
      const capped = !on || capHeld.current || (await handCap(link));
      return capped ? link.set(on, (await link.state()).always) : null;
    }).then(
      (state) => {
        if (state === null) {
          setCapFailed(true);
          then?.(null);
          return;
        }
        setAgents(state);
        saveAgents({ on: state.on, always: state.always });
        // The status line no longer says that they are off.
        if (state.on && stateNow.current.kind === 'agentsKeptOff') doc.say({ kind: 'agentsTurnedOn' });
        then?.(state);
      },
      () => then?.(null),
    );
  };
  // How many findings an agent files before the user is asked
  // whether it may file more (ASVS V2.4.1, #1151), the Agents dialog's
  // number: kept per user once the link has it, so what the dialog shows is
  // what the link holds.
  const [findingsCap, setFindingsCapShown] = useState<number>(loadFindingsCap);
  const setFindingsCap = (cap: number) => {
    const link = core?.agents;
    if (!link) return;
    // Kept within its turn: the link turned on just after takes this number, not the one before (#1922).
    const taken = async () => {
      const state = await link.setFindingsCap(cap);
      saveFindingsCap(cap);
      capHeld.current = true;
      // Kept off for want of it, though the user has agents on: on now, as the next start would have them.
      if (!capFailedNow.current || state.on || !loadAgents().on) return { state, on: false };
      return link.set(true, state.always).then(
        (state) => ({ state, on: state.on }),
        () => ({ state, on: false }),
      );
    };
    // Not taken: the number stays as it was, and is handed over again, as the
    // link may hold the one refused, for a core started in place of one
    // stopped. Refused too, agents are not left on without it.
    const refused = async () => {
      if (await handCap(link)) return null;
      const state = await link.state();
      return state.on ? link.set(false, state.always) : null;
    };
    inTurn(() =>
      taken().then(
        // A question it answered goes at once.
        ({ state, on }) => {
          setAgents(state);
          setCapFailed(false);
          setFindingsCapShown(cap);
          if (on) doc.say({ kind: 'agentsTurnedOn' });
        },
        async () => {
          const off = await refused().catch(() => null);
          if (off === null) return doc.say({ kind: 'agentFindingsCapNotSet' });
          setAgents(off);
          setCapFailed(true);
          doc.say({ kind: 'agentsKeptOff' });
        },
      ),
    ).catch(() => undefined);
  };
  // The review request's Turn on agents (R10 of the UI text plan): as the
  // dialog's checkbox. In the browser an agent pairs with a code, which the
  // dialog shows: it opens to show it. Not turned on, or on with its link
  // not started, the dialog opens too: it says why.
  const turnOn = () =>
    setOn(true, (state) => {
      if (state?.on && !state.failed) doc.say({ kind: 'agentsTurnedOn' });
      if (!state?.on || state.failed || state.pairing) setShown(true);
    });
  const answer = (id: string, given: AgentAnswer, library: boolean) => {
    const link = core?.agents;
    if (!link) return;
    link.answer(id, given, library).then(
      (state) => {
        setAgents(state);
        // Always for this client is kept per user (DL7).
        saveAgents({ on: loadAgents().on, always: state.always });
      },
      // The question is gone, as when the case changed: what waits now is read again.
      () => {
        link.state().then(setAgents, () => undefined);
      },
    );
  };
  // The status line is read again once Agents closes. Like the result
  // beside Copy, it must belong to the latest press, even if a browser
  // permission prompt delayed the first answer (#1133).
  const lastCopy = useRef(0);
  const copy = async (text: string, client?: string): Promise<boolean> => {
    const press = ++lastCopy.current;
    let copied = false;
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
    } catch {
      // The clipboard may be unavailable, or permission refused.
    }
    if (press === lastCopy.current) {
      if (client === undefined) {
        doc.say({ kind: 'pairingCopied', copied });
        // Give the agent time to answer once the code was copied (#1465).
        if (copied) core?.agents?.codeCopied?.();
      } else {
        doc.say({ kind: 'setupCopied', client, copied });
      }
    }
    return copied;
  };
  // The dialog shows the agents as the shell has them now.
  const show = () => {
    const link = core?.agents;
    if (!link) return;
    // af-mcp as the desktop has it, for the setup of each client (RA17);
    // none in the browser, or where the shell could not say.
    Promise.all([link.state(), link.server().catch(() => null)]).then(
      ([state, at]) => {
        setAgents(state);
        setServer(at);
        setShown(true);
      },
      () => undefined,
    );
  };
  const withdrawLibrary = (client: string) => {
    const link = core?.agents;
    if (!link) return;
    link.withdrawLibrary(client).then(setAgents, () => {
      link.state().then(setAgents, () => undefined);
    });
  };
  /** Always withdrawn from `client`: whether the shell has it withdrawn, which the status line says too. */
  const withdrawAlways = (client: string): Promise<boolean> => {
    const link = core?.agents;
    if (!link) return Promise.resolve(false);
    const named = clientName(agents?.clients.find((each) => each.name === client)?.title ?? client, t);
    // Kept per user as the shell has it once withdrawn, as Always was kept (DL7, #1280): the page's storage
    // follows the shell, so a withdrawal is never undone by the setting handed over again.
    const kept = (state: Agents) => {
      setAgents(state);
      const withdrawn = !state.always.includes(client);
      // On as the user set it: agents kept off for want of the limit are tried again at the next start (#1922).
      if (withdrawn) saveAgents({ on: loadAgents().on, always: state.always });
      doc.say({ kind: 'agentAlwaysStopped', client: named, stopped: withdrawn });
      return withdrawn;
    };
    // In turn with the setting handed over, which would give it back.
    return inTurn(() => link.withdrawAlways(client)).then(kept, () =>
      // Not answered: the shell is read again; a core started in place of one that stopped has it as the
      // page last gave it, without the client (#1280).
      link.state().then(kept, () => {
        doc.say({ kind: 'agentAlwaysStopped', client: named, stopped: false });
        return false;
      }),
    );
  };
  return {
    agents,
    handOverFailed,
    capFailed,
    /** The Agents dialog, and af-mcp as it was when the dialog opened. */
    shown,
    server,
    show,
    close: () => setShown(false),
    /** The time, moved on while agents are on. */
    now,
    news,
    forgetNews: () => setNews([]),
    unseen,
    /** The row `key` was chosen in the Review tab. */
    seen: (key: string) =>
      setUnseen((before) => {
        const next = new Set(before);
        next.delete(key);
        return next;
      }),
    setOn,
    copy,
    turnOn,
    findingsCap,
    setFindingsCap,
    answer,
    withdrawLibrary,
    withdrawAlways,
  };
}
