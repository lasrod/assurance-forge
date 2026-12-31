import { describe, expect, it } from 'vitest';
import type { Agents } from '../core/Core';
import { CONNECTED_FOR } from './agents';
import { agentsButtonState } from './agentsButton';

const NOW = 1_000_000;
const base: Agents = { on: true, listening: true, failed: null, asks: [], clients: [], always: [], activity: null };
const called = (at: number): Agents['clients'][number] => ({
  name: 'claude-code',
  title: 'Claude Code',
  reads: true,
  files: false,
  saves: false,
  citedFiles: false,
  library: false,
  requests: [{ tool: 'review', at, code: null }],
});
const state = (agents: Agents | null) => {
  const { key, values, tone, starting } = agentsButtonState(agents, NOW);
  return { key, values, tone, starting };
};

describe('the agents button (#1464)', () => {
  it('waits while the shell has not said, and says off while off', () => {
    expect(state(null)).toEqual({ key: 'agentsButtonStarting', values: undefined, tone: 'neutral', starting: true });
    // Off wins over a call made before it was turned off.
    expect(state({ ...base, on: false, clients: [called(NOW - 1000)] }).key).toBe('agentsButtonOff');
  });

  it('says a link that did not start, as an error, and one not listening yet as starting', () => {
    expect(state({ ...base, listening: false, failed: 'AF-MCP-001' })).toMatchObject({ key: 'agentsButtonFailed', tone: 'error' });
    expect(agentsButtonState(null, NOW, true)).toMatchObject({ key: 'agentsButtonFailed', tone: 'error', starting: false });
    expect(state({ ...base, listening: false })).toMatchObject({ key: 'agentsButtonStarting', starting: false });
  });

  it('says agents kept off for want of the user’s limit as not started, not as off (#1922)', () => {
    expect(agentsButtonState({ ...base, on: false }, NOW, false, true)).toMatchObject({ key: 'agentsButtonFailed', tone: 'error', starting: false });
  });

  it('names the agent at work lately, and only lately', () => {
    expect(state({ ...base, clients: [called(NOW - 1000)] })).toMatchObject({ key: 'agentsStatus', values: { client: 'Claude Code' }, tone: 'success' });
    expect(state({ ...base, clients: [called(NOW - CONNECTED_FOR - 1)] })).toMatchObject({ key: 'agentsButtonOn', tone: 'success' });
  });

  it('in the browser, says the pairing: blocked, refused, waiting, paired', () => {
    const pairing = (state: 'dialing' | 'connected' | 'refused' | 'differs' | 'blocked') => ({ ...base, pairing: { code: 'ABCD', state, refused: null } });
    expect(state(pairing('blocked'))).toMatchObject({ key: 'agentsButtonBlocked', tone: 'error' });
    expect(state(pairing('refused'))).toMatchObject({ key: 'agentsButtonRefused', tone: 'warning' });
    expect(state(pairing('differs'))).toMatchObject({ key: 'agentsButtonDiffers', tone: 'warning' });
    expect(state(pairing('dialing'))).toMatchObject({ key: 'agentsButtonDialing', tone: 'neutral' });
    expect(state(pairing('connected'))).toMatchObject({ key: 'agentsButtonPaired', tone: 'success' });
    // A call made lately names its agent over the pairing's state.
    expect(state({ ...pairing('connected'), clients: [called(NOW - 1000)] }).key).toBe('agentsStatus');
  });
});
