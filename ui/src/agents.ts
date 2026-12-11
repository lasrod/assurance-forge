// Agents over MCP (milestone 5, step 2; DL5, DL7, DL10, DL19 of "Agents
// over MCP on the desktop" in ARCHITECTURE.md): the setting and the clients
// always allowed to file, kept per user as the layout is, and which agent
// the status bar names.

import type { AgentChallenges, Agents } from './core/Core';

const AGENTS_KEY = 'assurance-forge.agents.v1';
const CHALLENGES_KEY = 'assurance-forge.agent-challenges.v1';
const SAVE_ON_ACCEPT_KEY = 'assurance-forge.save-on-accept.v1';

/** What the page keeps of agents: Agents (MCP) on or off, and the clients always allowed to file. */
export interface AgentsSetting {
  on: boolean;
  always: string[];
}

const OFF: AgentsSetting = { on: false, always: [] };

/** The setting kept; off, with nobody always allowed, when none is or it cannot be read. */
export function loadAgents(): AgentsSetting {
  try {
    const stored = JSON.parse(localStorage.getItem(AGENTS_KEY) ?? 'null') as unknown;
    if (typeof stored !== 'object' || stored === null) return OFF;
    const { on, always } = stored as { on?: unknown; always?: unknown };
    return {
      on: on === true,
      always: Array.isArray(always) ? always.filter((name): name is string => typeof name === 'string') : [],
    };
  } catch {
    return OFF;
  }
}

export function saveAgents(setting: AgentsSetting): void {
  try {
    localStorage.setItem(AGENTS_KEY, JSON.stringify(setting));
  } catch {
    // Not kept: the setting holds for this session only.
  }
}

const CHALLENGES: readonly AgentChallenges[] = ['whenAsked', 'whileBuilding', 'never'];

/**
 * When an agent may challenge (CR11 of the challenge round), kept per user
 * as the setting is; When I ask when none is kept or it cannot be read.
 */
export function loadAgentChallenges(): AgentChallenges {
  try {
    const stored = localStorage.getItem(CHALLENGES_KEY);
    return CHALLENGES.find((setting) => setting === stored) ?? 'whenAsked';
  } catch {
    return 'whenAsked';
  }
}

export function saveAgentChallenges(setting: AgentChallenges): void {
  try {
    localStorage.setItem(CHALLENGES_KEY, setting);
  } catch {
    // Not kept: the setting holds for this session only.
  }
}

/**
 * Save when I accept a proposal (SG9 of the agent save plan): kept per user
 * as the challenge setting is, never in a file; off until the user turns it
 * on, and when what is kept cannot be read.
 */
export function loadSaveOnAccept(): boolean {
  try {
    return localStorage.getItem(SAVE_ON_ACCEPT_KEY) === 'on';
  } catch {
    return false;
  }
}

export function saveSaveOnAccept(on: boolean): void {
  try {
    localStorage.setItem(SAVE_ON_ACCEPT_KEY, on ? 'on' : 'off');
  } catch {
    // Not kept: the setting holds for this session only.
  }
}

/** How long after its last request an agent counts as connected (DL10). */
export const CONNECTED_FOR = 2 * 60 * 1000;

/**
 * The agent the status bar names (DL10), by its title when it gives one:
 * the one that called last, if it
 * called within {@link CONNECTED_FOR} of `now` and the link is on; null
 * otherwise.
 */
export function connectedAgent(agents: Agents | null, now: number): string | null {
  if (!agents?.on) return null;
  let latest: { name: string; at: number } | null = null;
  for (const client of agents?.clients ?? []) {
    const last = client.requests.at(-1);
    if (last && (!latest || last.at > latest.at)) latest = { name: client.title ?? client.name, at: last.at };
  }
  return latest && now - latest.at <= CONNECTED_FOR ? latest.name : null;
}
