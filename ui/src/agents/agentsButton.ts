// The menu bar's agents button (#1464): whether agents are on, and whether
// one is at work, always in view. One state from what the shell says of its
// link (DL5, DL10) and, in the browser, of its pairing (WL5, WL10). Its words
// say the state; the tone's glyph only repeats them (DATUM, StatusBarButton).

import type { Agents } from '../core/Core';
import { connectedAgent } from './agents';
import type { MessageKey } from '../i18n/messages';

export type AgentsButtonTone = 'neutral' | 'success' | 'warning' | 'error';

export interface AgentsButtonState {
  /** The words, a message key and what it takes. */
  key: MessageKey;
  values?: Record<string, string>;
  tone: AgentsButtonTone;
  /** The shell has not said yet: the button waits, and says so. */
  starting: boolean;
}

/**
 * The button's state, checked in order: not yet known, off, could not
 * start, the browser's pairing refused or blocked or waiting, an agent at
 * work lately (named), the browser paired, on.
 *
 * A link not listening, with no reason given, is starting, never "on".
 * The desktop sees no af-mcp until it calls: "Agent: {client}" means it
 * called within the last two minutes, and the words never say "connected"
 * there. Only the browser's pairing is a link it can see.
 *
 * `capFailed`: kept off, as the link did not take the user's limit on
 * findings (#1922), which the dialog says.
 */
export function agentsButtonState(agents: Agents | null, now: number, handOverFailed = false, capFailed = false): AgentsButtonState {
  // The shell never answered: its link could not be handed the setting.
  if (agents === null) return handOverFailed ? { key: 'agentsButtonFailed', tone: 'error', starting: false } : { key: 'agentsButtonStarting', tone: 'neutral', starting: true };
  if (!agents.on && capFailed) return { key: 'agentsButtonFailed', tone: 'error', starting: false };
  if (!agents.on) return { key: 'agentsButtonOff', tone: 'neutral', starting: false };
  if (agents.failed !== null) return { key: 'agentsButtonFailed', tone: 'error', starting: false };
  const pairing = agents.pairing ?? null;
  if (pairing?.state === 'blocked') return { key: 'agentsButtonBlocked', tone: 'error', starting: false };
  if (pairing?.state === 'refused') return { key: 'agentsButtonRefused', tone: 'warning', starting: false };
  if (pairing?.state === 'differs') return { key: 'agentsButtonDiffers', tone: 'warning', starting: false };
  if (pairing?.state === 'dialing' || pairing?.state === 'unanswered') return { key: 'agentsButtonDialing', tone: 'neutral', starting: false };
  // On, but the link does not listen yet, and has not said why not.
  if (pairing === null && !agents.listening) return { key: 'agentsButtonStarting', tone: 'neutral', starting: false };
  const client = connectedAgent(agents, now);
  if (client !== null) return { key: 'agentsStatus', values: { client }, tone: 'success', starting: false };
  if (pairing?.state === 'connected') return { key: 'agentsButtonPaired', tone: 'success', starting: false };
  // On and listening: marked as a link that is up, apart from off at a glance (#1464).
  return { key: 'agentsButtonOn', tone: 'success', starting: false };
}
