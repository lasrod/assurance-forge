// What Assurance Forge Connect's shell (crates/af-connect-app) does for its page.

import type { AgentFile, AgentServer, AgentTools } from '../core/Core';

/** What the program's shell does for its page. */
export interface ConnectShell {
  version: () => Promise<string>;
  server: () => Promise<AgentServer | null>;
  tools: AgentTools;
  openFile: (which: AgentFile) => Promise<void>;
  openWebApplication: () => Promise<void>;
  quit: () => void;
}
