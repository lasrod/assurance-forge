// Agents over MCP as the page holds them (milestone 5): whether they are on and
// what they may do, handed to the shell and kept per user; the questions they
// ask; and what they filed that the user has not been to see (DL5 to DL10).

import { useEffect, useRef, useState } from 'react';
import { clientName } from './agentNames';
import { unsettledNews, withNews, type AgentNews } from './agentNotice';
import { agentsKeptChanged, loadAgentChallenges, loadAgents, loadFindingsCap, saveAgentChallenges, saveAgents, saveFindingsCap } from './agents';
import type { AgentAnswer, AgentChallenges, AgentFiled, AgentSaved, Agents, AgentServer, Core, OutlineRow, Review } from '../core/Core';
import type { Language, MessageKey } from '../i18n/messages';
import type { CaseDocument } from '../document/useDocument';
import type { DocumentState } from '../document/documentState';
import { itemKey } from '../review/ReviewPanel';
import { nodeChecks } from '../review/reviewRequest';
import { elementName } from '../i18n/problems';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function useAgents(
  core: Core | null,
  { opened, state, review, outline, passesOf, language, t, doc }: { opened: number; state: DocumentState; review: Review | null; outline: readonly OutlineRow[]; passesOf: (profile: string) => readonly string[] | null; language: Language; t: T; doc: Pick<CaseDocument, 'say' | 'sayNews' | 'agentSaved' | 'reviewChanged'> },
) {
  // Agents over MCP (milestone 5, step 2): the setting the page keeps,
  // handed to the shell; the questions; what an agent filed (DL5 to DL10).
  const [agents, setAgents] = useState<Agents | null>(null);
  // The shell's link could not be handed the setting at the start (#1464): the agents button says so.
  const [handOverFailed, setHandOverFailed] = useState(false);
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
  const say = (what: AgentFiled) => {
    const row = what.node ? outline.find((candidate) => candidate.id === what.node) : undefined;
    const node = row ? elementName({ id: row.id, identifier: row.identifier, kind: row.kind }, language) : (what.node ?? '');
    doc.sayNews({ kind: 'agentFiled', client: clientName(what.client, t), what: what.kind, id: what.id ?? '', node });
  };
  // A node has several checks, and each that finds nothing is a mark: the
  // status line, a live region, says the node once, when the review read
  // again has its last check (#1506). A finding is said as it is filed, and
  // stands for the checks before it.
  const marked = useRef(new Map<string, AgentFiled>());
  useEffect(() => marked.current.clear(), [opened]);
  useEffect(() => {
    if (marked.current.size === 0) return;
    const checks = nodeChecks(review, passesOf);
    for (const [node, what] of [...marked.current]) {
      if (checks.get(node)?.check !== 'checked') continue;
      marked.current.delete(node);
      say(what);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps -- said when the review or the catalogue changes, never for a new `say`
  }, [review, passesOf]);
  agentFiled.current = (what) => {
    doc.reviewChanged();
    if (what.kind === 'mark' && what.node) marked.current.set(what.node, what);
    else {
      if (what.node) marked.current.delete(what.node);
      say(what);
    }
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
    // When an agent may challenge goes first: no call is answered before
    // the link is on (CR11 of the challenge round).
    const handOver = () =>
      link
        .setChallenges(loadAgentChallenges())
        .catch(() => undefined)
        // The cap on an agent's findings too (#1151): no finding is counted
        // against another before the link is on.
        .then(() => link.setFindingsCap(loadFindingsCap()))
        .catch(() => undefined)
        .then(() => link.set(kept.on, kept.always))
        .then(
        (state) => {
          if (live) setAgents(state);
        },
        // The agents button says so, rather than starting for ever (#1464).
        () => {
          if (live) setHandOverFailed(true);
        },
      );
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
    // Kept only once the shell has it: the box and what is kept agree. With
    // the clients always allowed as the shell holds them now, not as they
    // were shown: one withdrawn just before is not given back (#1280).
    inTurn(() => link.state().then((now) => link.set(on, now.always)))
      .then(
      (state) => {
        setAgents(state);
        saveAgents({ on: state.on, always: state.always });
        then?.(state);
      },
      () => then?.(null),
    );
  };
  // When an agent may challenge (CR11 of the challenge round), the Agents
  // dialog's choice: kept per user once the core has it, so what the dialog
  // shows is what the core holds.
  const [challenges, setChallengesShown] = useState<AgentChallenges>(loadAgentChallenges);
  const setChallenges = (setting: AgentChallenges) => {
    const link = core?.agents;
    if (!link) return;
    handedOver.current
      .then(() => link.setChallenges(setting))
      .then(
        () => {
          setChallengesShown(setting);
          saveAgentChallenges(setting);
        },
        // Not taken: the choice stays as it was, and the status says so.
        () => doc.say({ kind: 'agentChallengesNotSet' }),
      );
  };
  // How many findings an agent files before the user is asked
  // whether it may file more (ASVS V2.4.1, #1151), the Agents dialog's
  // number: kept per user once the link has it, as the challenge setting is.
  const [findingsCap, setFindingsCapShown] = useState<number>(loadFindingsCap);
  const setFindingsCap = (cap: number) => {
    const link = core?.agents;
    if (!link) return;
    handedOver.current
      .then(() => link.setFindingsCap(cap))
      .then(
        // A question it answered goes at once.
        (state) => {
          setAgents(state);
          setFindingsCapShown(cap);
          saveFindingsCap(cap);
        },
        // Not taken: the number stays as it was, and the status says so.
        () => doc.say({ kind: 'agentFindingsCapNotSet' }),
      );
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
        saveAgents({ on: state.on, always: state.always });
      },
      // The question is gone, as when the case changed: what waits now is read again.
      () => {
        link.state().then(setAgents, () => undefined);
      },
    );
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
      if (withdrawn) saveAgents({ on: state.on, always: state.always });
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
    turnOn,
    challenges,
    setChallenges,
    findingsCap,
    setFindingsCap,
    answer,
    withdrawLibrary,
    withdrawAlways,
  };
}
