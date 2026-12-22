// How the interface names an MCP client (DL7, MF8): by the name it says it
// has, or, for one with none, as an agent with no name. The core stamps what
// such a client files with a blank name (#965).

import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** A client by its name, or as unnamed: the name is what it says it is (DL7). */
export function clientName(name: string, t: T): string {
  return name.trim() === '' ? t('agentsUnnamed') : name;
}

/**
 * A client as the review's words name it after "the agent" (MF8): one with
 * no name, which the core stamps blank (#965), as an agent with no name.
 */
export function agentName(name: string, t: T): string {
  return name.trim() === '' ? t('agentsUnnamedAfterAgent') : name;
}
