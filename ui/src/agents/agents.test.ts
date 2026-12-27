import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CONNECTED_FOR, connectedAgent, loadAgentChallenges, loadAgents, loadFindingsCap, loadSaveOnAccept, saveAgentChallenges, saveAgents, saveFindingsCap, saveSaveOnAccept, sessionsAsking } from './agents';
import type { Agents } from '../core/Core';

const agents = (clients: Agents['clients']): Agents => ({ on: true, listening: true, failed: null, asks: [], clients, always: [], activity: null });
const client = (name: string, ats: number[]) => ({
  name,
  title: null as string | null,
  reads: true,
  files: false,
  saves: false,
  citedFiles: false,
  library: false,
  requests: ats.map((at) => ({ tool: 'review', at, code: null })),
});

describe('the sessions that ask (#1735)', () => {
  it('counts the questions of the same client for the same thing as the one shown', () => {
    const ask = (id: string, client: string, need: Agents['asks'][number]['need']) => ({ id, client, title: null, need, filed: null, batch: null });
    const first = ask('A1', 'Claude Code', 'read');
    expect(sessionsAsking([])).toBe(0);
    expect(sessionsAsking([first, ask('A2', 'Codex', 'read'), ask('A3', 'Claude Code', 'save')])).toBe(1);
    expect(sessionsAsking([first, ask('A2', 'Codex', 'read'), ask('A3', 'Claude Code', 'read')])).toBe(2);
  });
});

describe('the Agents (MCP) setting kept per user (DL5, DL7)', () => {
  // The browser's storage, in memory: the tests run without a browser.
  beforeEach(() => {
    const kept = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => kept.get(key) ?? null,
      setItem: (key: string, value: string) => void kept.set(key, value),
      removeItem: (key: string) => void kept.delete(key),
    });
  });
  afterEach(() => vi.unstubAllGlobals());

  it('is off, with nobody always allowed, until set; then as set', () => {
    expect(loadAgents()).toEqual({ on: false, always: [] });
    saveAgents({ on: true, always: ['Claude Code'] });
    expect(loadAgents()).toEqual({ on: true, always: ['Claude Code'] });
  });

  it('reads anything else as off', () => {
    localStorage.setItem('assurance-forge.agents.v1', '{"on":"yes","always":["Codex",3]}');
    expect(loadAgents()).toEqual({ on: false, always: ['Codex'] });
    localStorage.setItem('assurance-forge.agents.v1', 'not json');
    expect(loadAgents()).toEqual({ on: false, always: [] });
  });

  it('keeps when an agent may challenge, When I ask until set (CR11 of the challenge round)', () => {
    expect(loadAgentChallenges()).toBe('whenAsked');
    saveAgentChallenges('never');
    expect(loadAgentChallenges()).toBe('never');
    saveAgentChallenges('whileBuilding');
    expect(loadAgentChallenges()).toBe('whileBuilding');
    // Kept apart from the setting, which it leaves as it was.
    expect(loadAgents()).toEqual({ on: false, always: [] });
    localStorage.setItem('assurance-forge.agent-challenges.v1', 'always');
    expect(loadAgentChallenges()).toBe('whenAsked');
  });

  it('keeps Save when I accept a proposal, off until set (SG9 of the agent save plan)', () => {
    expect(loadSaveOnAccept()).toBe(false);
    saveSaveOnAccept(true);
    expect(loadSaveOnAccept()).toBe(true);
    // Kept apart from the other settings, which it leaves as they were.
    expect(loadAgents()).toEqual({ on: false, always: [] });
    expect(loadAgentChallenges()).toBe('whenAsked');
    saveSaveOnAccept(false);
    expect(loadSaveOnAccept()).toBe(false);
    localStorage.setItem('assurance-forge.save-on-accept.v1', 'true');
    expect(loadSaveOnAccept()).toBe(false);
  });

  it('keeps how many findings an agent files before you are asked, 50 until set (#1151)', () => {
    expect(loadFindingsCap()).toBe(50);
    saveFindingsCap(120);
    expect(loadFindingsCap()).toBe(120);
    // Kept apart from the other settings, which it leaves as they were.
    expect(loadAgentChallenges()).toBe('whenAsked');
    // Anything but a whole number within 1 to 500 is read as the default.
    for (const kept of ['0', '501', '12.5', 'many', '']) {
      localStorage.setItem('assurance-forge.agent-findings-cap.v1', kept);
      expect(loadFindingsCap()).toBe(50);
    }
  });

  it('is off when the storage cannot be read', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('denied');
      },
      setItem: () => {
        throw new Error('denied');
      },
    });
    expect(loadSaveOnAccept()).toBe(false);
    expect(() => saveSaveOnAccept(true)).not.toThrow();
    expect(loadFindingsCap()).toBe(50);
    expect(() => saveFindingsCap(10)).not.toThrow();
  });
});

describe('the agent the status bar names (DL10)', () => {
  it('is the one that called last, while it called lately', () => {
    const now = 1_000_000;
    const both = agents([client('Codex', [now - 5000]), client('Claude Code', [now - 9000, now - 1000])]);
    expect(connectedAgent(both, now)).toBe('Claude Code');
    // Claude Code called last, 1000 ms before now.
    expect(connectedAgent(both, now - 1000 + CONNECTED_FOR)).toBe('Claude Code');
    expect(connectedAgent(both, now - 1000 + CONNECTED_FOR + 1)).toBeNull();
    expect(connectedAgent(agents([client('Codex', [])]), now)).toBeNull();
    expect(connectedAgent(null, now)).toBeNull();
  });

  it('is named by its title when it gives one', () => {
    const now = 1_000_000;
    expect(connectedAgent(agents([{ ...client('claude-code', [now - 1000]), title: 'Claude Code' }]), now)).toBe('Claude Code');
  });

  it('is none once the link is off: no agent can be connected', () => {
    const now = 1_000_000;
    expect(connectedAgent({ ...agents([client('Claude Code', [now - 1000])]), on: false }, now)).toBeNull();
  });
});
