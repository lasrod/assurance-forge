import { describe, expect, it, vi } from 'vitest';
import type { AgentFiled } from '../../../crates/af-api/bindings/api';
import { DIAL_EVERY, PAIRED_WITHIN, UNANSWERED_AFTER, AGENTS_PORT, CODE_LENGTH, codeGroups, createWebAgents, newCode, proof, settingWithout, shownCode, type Socket, type WorkerAgents } from './webAgents';
import type { ShellAgents } from './Core';
import { POISONED, WORKER_DISPOSED } from './workerLink';

/** The code the page shows in these tests: 26 symbols (WL5). */
const CODE = 'K7QM4TXD9PWRH2FB3NCE6V8GJA';

/** A WebSocket in the test: what the page sent, and af-mcp's side to drive. */
function fakeSocket(url: string) {
  const sent: string[] = [];
  let closed = false;
  const socket: Socket = {
    send: (data) => void sent.push(data),
    close: () => {
      if (closed) return;
      closed = true;
      socket.onclose?.({} as CloseEvent);
    },
    onopen: null,
    onmessage: null,
    onclose: null,
    onerror: null,
  };
  return {
    url,
    socket,
    sent,
    closed: () => closed,
    open: () => socket.onopen?.({} as Event),
    say: (message: unknown) => socket.onmessage?.({ data: JSON.stringify(message) } as MessageEvent),
    /** af-mcp went away, or never listened. */
    drop: () => socket.close(),
  };
}

const NONE: ShellAgents = { on: false, listening: false, failed: null, asks: [], clients: [], always: [], activity: null };

/** The core's worker in the test: what it was asked, and the replies it gives. */
function fakeWorker() {
  const asked: { method: string; args: unknown[] }[] = [];
  const worker: WorkerAgents = {
    reply: async (instance, call) => {
      asked.push({ method: 'reply', args: [instance, call] });
      const filed: AgentFiled[] = JSON.parse(call).tool === 'file_finding' ? [{ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G1' }] : [];
      return { reply: { reply: 'answer', answer: { echo: JSON.parse(call).tool } }, changed: true, filed };
    },
    state: async (on, listening, failed) => ({ ...NONE, on, listening, failed }),
    set: async (on, always) => void asked.push({ method: 'set', args: [on, always] }),
    answer: async (id, answer, library) => void asked.push({ method: 'answer', args: [id, answer, library] }),
    withdrawLibrary: async (client) => void asked.push({ method: 'withdrawLibrary', args: [client] }),
    withdrawAlways: async (client) => void asked.push({ method: 'withdrawAlways', args: [client] }),
    setChallenges: async (setting) => void asked.push({ method: 'setChallenges', args: [setting] }),
    setFindingsCap: async (cap) => void asked.push({ method: 'setFindingsCap', args: [cap] }),
    sessionEnded: async (session) => void asked.push({ method: 'sessionEnded', args: [session] }),
    tell: async (requested, selected, caseName) => void asked.push({ method: 'tell', args: [requested, selected, caseName] }),
    tellPatterns: async (patterns) => void asked.push({ method: 'tellPatterns', args: [patterns] }),
  };
  return { worker, asked };
}

function memoryStorage() {
  const kept = new Map<string, string>();
  return {
    kept,
    storage: {
      getItem: (key: string) => kept.get(key) ?? null,
      setItem: (key: string, value: string) => void kept.set(key, value),
      removeItem: (key: string) => void kept.delete(key),
    },
  };
}

/** The page's link with everything it reaches stood in for: sockets dialled, the clock, the storage. */
function setUp(code = CODE) {
  const sockets: ReturnType<typeof fakeSocket>[] = [];
  const timers: { run: () => void; due: number }[] = [];
  let now = 0;
  const { worker, asked } = fakeWorker();
  const { storage, kept } = memoryStorage();
  let blocked = false;
  const link = createWebAgents({
    worker,
    port: 47999,
    dial: (url) => {
      const made = fakeSocket(url);
      sockets.push(made);
      return made.socket;
    },
    storage,
    later: (run, ms) => {
      const timer = { run, due: now + ms };
      timers.push(timer);
      return () => {
        const at = timers.indexOf(timer);
        if (at >= 0) timers.splice(at, 1);
      };
    },
    blocked: async () => blocked,
    code: () => code,
  });
  /** Lets `ms` pass: each timer due by then runs in its turn. */
  const pass = (ms: number) => {
    const until = now + ms;
    for (;;) {
      const next = timers.filter((timer) => timer.due <= until).sort((a, b) => a.due - b.due)[0];
      if (!next) break;
      timers.splice(timers.indexOf(next), 1);
      now = next.due;
      next.run();
    }
    now = until;
  };
  const tick = () => pass(DIAL_EVERY);
  return { link, sockets, asked, kept, worker, tick, pass, block: () => void (blocked = true) };
}

/**
 * Lets the page's queued work run, where nothing it does can be waited on:
 * the welcome, and a check that nothing happened. What can be seen, such as
 * a reply or the connection's end, is waited on itself (#1063).
 */
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

/** Plays af-mcp's side of the pairing on `made`, holding `code`; true once the page proved it. */
async function pair(made: ReturnType<typeof fakeSocket>, code: string, session = 'af-mcp-1'): Promise<boolean> {
  made.open();
  const hello = JSON.parse(made.sent[0]) as { pair: { page: string } };
  made.say({ challenge: { mcp: 'bb', proof: await proof(code, 'af-mcp', hello.pair.page, 'bb') } });
  // The page's proofs take as long as the machine takes: until it answered, or ended the connection.
  await vi.waitFor(() => expect(made.sent.length > 1 || made.closed()).toBe(true));
  const answer = made.sent[1] ? (JSON.parse(made.sent[1]) as { proof: string }) : null;
  if (!answer || answer.proof !== (await proof(code, 'page', hello.pair.page, 'bb'))) return false;
  made.say({ welcome: { session } });
  await settle();
  return true;
}

describe('the pairing code (WL5)', () => {
  it('is 26 symbols of Crockford’s base 32, 130 bits from the browser’s generator, shown in groups of four and a last of two', () => {
    const code = newCode();
    expect(code).toMatch(/^[0-9A-HJKMNP-TV-Z]{26}$/);
    expect(code).toHaveLength(CODE_LENGTH);
    // One random byte to a symbol, its low five bits: 26 symbols of 5 bits each, at least the 128 bits ASVS L2 asks (V11.5.1).
    const asked: number[] = [];
    newCode((bytes) => {
      asked.push(bytes.length);
      return crypto.getRandomValues(bytes);
    });
    expect(asked).toEqual([26]);
    expect(CODE_LENGTH * Math.log2(32)).toBeGreaterThanOrEqual(128);
    // Every byte reaches a symbol, and every symbol is reached: none is left out or favoured.
    expect(newCode((bytes) => bytes.map((_, at) => at * 16 + 31))).toBe('ZFZFZFZFZFZFZFZFZFZFZFZFZF');
    expect(newCode((bytes) => bytes.map((_, at) => at + 32 * (at % 8)))).toBe('0123456789ABCDEFGHJKMNPQRS');
    expect(newCode((bytes) => bytes.map((_, at) => 6 + at))).toBe('6789ABCDEFGHJKMNPQRSTVWXYZ');
    expect(shownCode(CODE)).toBe('K7QM-4TXD-9PWR-H2FB-3NCE-6V8G-JA');
    // Each group kept whole with its dash, so a line breaks only after a dash.
    expect(codeGroups(CODE)).toEqual(['K7QM-', '4TXD-', '9PWR-', 'H2FB-', '3NCE-', '6V8G-', 'JA']);
    expect(codeGroups(CODE).join('')).toBe(shownCode(CODE));
  });

  it('is proved as af-mcp proves it: HMAC-SHA-256 of the label and both nonces', async () => {
    // The same values af-mcp's own test holds (crates/af-mcp/src/web.rs).
    expect(await proof(CODE, 'page', 'aa', 'bb')).toBe('496fcb152807a24f50b7f9c0e5eaad68e396e2b7cc072493dd3c6b0f1326bc76');
    expect(await proof(CODE, 'af-mcp', 'aa', 'bb')).toBe('cabcc59d63cc4481799d1f644974c51e2ced5efd4918292fdc7c7b7e64ab20d0');
  });
});

describe('the web link', () => {
  it('dials nothing until Agents (MCP) is on, and stops when it is turned off', async () => {
    const { link, sockets, tick, kept } = setUp();
    tick();
    expect(sockets).toHaveLength(0);
    const on = await link.set(true, []);
    expect(sockets.map((made) => made.url)).toEqual(['ws://127.0.0.1:47999/']);
    expect(on.pairing).toEqual({ code: CODE, state: 'dialing', refused: null });
    expect(kept.size).toBe(1);
    // Nothing answers: it dials again, a while later.
    sockets[0].drop();
    expect(sockets).toHaveLength(1);
    tick();
    expect(sockets).toHaveLength(2);
    const off = await link.set(false, []);
    expect(off.pairing).toBeNull();
    expect(sockets[1].closed()).toBe(true);
    expect(kept.size).toBe(0);
    tick();
    expect(sockets).toHaveLength(2);
    expect(AGENTS_PORT).toBe(47613);
  });

  it('says that nothing has answered after a minute, dials on, and takes it back once af-mcp answers (#1465)', async () => {
    const { link, sockets, tick, pass } = setUp();
    let changes = 0;
    await link.listen(
      () => void (changes += 1),
      () => undefined,
    );
    const shown = async () => (await link.state()).pairing?.state;
    await link.set(true, []);
    // However long a browser holds a dial back: here one dial takes the whole minute.
    pass(UNANSWERED_AFTER - 1);
    expect(sockets).toHaveLength(1);
    expect(await shown()).toBe('dialing');
    changes = 0;
    pass(1);
    expect(await shown()).toBe('unanswered');
    // Said once, and it dials on.
    for (let at = 0; at < 3; at += 1) {
      sockets.at(-1)!.drop();
      tick();
    }
    pass(UNANSWERED_AFTER);
    expect(sockets).toHaveLength(4);
    expect(changes).toBe(1);
    // The code copied anew: the wait starts again, all of it.
    link.codeCopied!();
    expect(await shown()).toBe('dialing');
    pass(UNANSWERED_AFTER - 1);
    expect(await shown()).toBe('dialing');
    pass(1);
    expect(await shown()).toBe('unanswered');
    // An af-mcp that answers at last is paired with, for as long as it stays.
    expect(await pair(sockets.at(-1)!, CODE)).toBe(true);
    pass(UNANSWERED_AFTER);
    expect(await shown()).toBe('connected');
    // Gone again: a whole wait from then.
    sockets.at(-1)!.drop();
    expect(await shown()).toBe('dialing');
    pass(UNANSWERED_AFTER - 1);
    expect(await shown()).toBe('dialing');
    pass(1);
    expect(await shown()).toBe('unanswered');
    // Off: no wait is left to say anything.
    await link.set(false, []);
    changes = 0;
    pass(UNANSWERED_AFTER);
    expect(changes).toBe(0);
  });

  it('says that nothing has answered when what listens takes the connection and says nothing (#1737)', async () => {
    const { link, sockets, pass } = setUp();
    const shown = async () => (await link.state()).pairing?.state;
    await link.set(true, []);
    sockets[0].open();
    pass(UNANSWERED_AFTER - 1);
    expect(await shown()).toBe('dialing');
    pass(1);
    expect(await shown()).toBe('unanswered');
    // Nor does its leaving begin the wait anew.
    sockets[0].drop();
    expect(await shown()).toBe('unanswered');
    // af-mcp's first word is an answer.
    pass(DIAL_EVERY);
    expect(await pair(sockets[1], CODE)).toBe(true);
    expect(await shown()).toBe('connected');
  });

  it('withdraws what a session asked once its af-mcp is gone, not when only the connection is (#1761)', async () => {
    const { link, sockets, asked, tick } = setUp();
    const ended = () => asked.filter((each) => each.method === 'sessionEnded').map((each) => each.args[0]);
    let changes = 0;
    await link.listen(
      () => void (changes += 1),
      () => undefined,
    );
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    // The connection dropped, as after a sleep: one dial met nothing, the next is let in by the same session.
    sockets.at(-1)!.drop();
    tick();
    sockets.at(-1)!.drop();
    tick();
    expect(await pair(sockets.at(-1)!, CODE, 'one')).toBe(true);
    sockets.at(-1)!.drop();
    tick();
    sockets.at(-1)!.drop();
    await settle();
    expect(ended()).toEqual([]);
    // Nothing listens any more: it ended, said once.
    tick();
    changes = 0;
    sockets.at(-1)!.drop();
    await settle();
    expect(ended()).toEqual(['one']);
    expect(changes).toBeGreaterThan(0);
    for (let at = 0; at < 3; at += 1) {
      tick();
      sockets.at(-1)!.drop();
    }
    // Another session on the port, though no dial found it empty.
    tick();
    expect(await pair(sockets.at(-1)!, CODE, 'two')).toBe(true);
    expect(ended()).toEqual(['one']);
    sockets.at(-1)!.drop();
    tick();
    expect(await pair(sockets.at(-1)!, CODE, 'three')).toBe(true);
    expect(ended()).toEqual(['one', 'two']);
  });

  it('keeps what a session asked while the browser refuses the page its dials (#1761, WL10)', async () => {
    const { link, sockets, asked, tick, block } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    block();
    for (let at = 0; at < 4; at += 1) {
      sockets.at(-1)!.drop();
      await settle();
      tick();
    }
    expect(asked.filter((each) => each.method === 'sessionEnded')).toEqual([]);
  });

  it('takes a session to have ended once what is on the port refuses the page, but for having a page, or is no af-mcp (#1761, #1815)', async () => {
    const { link, sockets, asked, tick } = setUp();
    const ended = () => asked.filter((each) => each.method === 'sessionEnded').map((each) => each.args[0]);
    const refusals = {
      one: (made: ReturnType<typeof fakeSocket>) => made.say({ refused: { code: 'AF-MCP-020' } }),
      two: (made: ReturnType<typeof fakeSocket>) => made.say({ challenge: { mcp: 'bb', proof: 'of another code' } }),
      // Another program has the port, which af-mcp keeps while it runs (#1815).
      three: (made: ReturnType<typeof fakeSocket>) => made.say({ hello: 'you' }),
      four: (made: ReturnType<typeof fakeSocket>) => made.say({ welcome: { session: 'four' } }),
      // Not one greeting: read as none.
      five: (made: ReturnType<typeof fakeSocket>) => made.say({ refused: null, welcome: { session: 'other' } }),
      six: (made: ReturnType<typeof fakeSocket>) => made.say({ challenge: {}, refused: { code: 'AF-MCP-022' } }),
    };
    await link.set(true, []);
    const before: string[] = [];
    for (const [session, refuse] of Object.entries(refusals)) {
      expect(await pair(sockets.at(-1)!, CODE, session)).toBe(true);
      sockets.at(-1)!.drop();
      // It may hold this page's own last connection still.
      tick();
      sockets.at(-1)!.open();
      sockets.at(-1)!.say({ refused: { code: 'AF-MCP-022' } });
      await settle();
      expect(ended()).toEqual(before);
      sockets.at(-1)!.drop();
      tick();
      sockets.at(-1)!.open();
      refuse(sockets.at(-1)!);
      await settle();
      before.push(session);
      expect(ended()).toEqual(before);
      sockets.at(-1)!.drop();
      tick();
    }
  });

  it('takes a session to have ended once what is on the port leaves twice with no word, not once (#1815)', async () => {
    const { link, sockets, asked, tick } = setUp();
    const ended = () => asked.filter((each) => each.method === 'sessionEnded').map((each) => each.args[0]);
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    sockets[0].drop();
    for (const known of [[], ['one']]) {
      tick();
      sockets.at(-1)!.open();
      sockets.at(-1)!.drop();
      await settle();
      expect(ended()).toEqual(known);
    }
    expect((await link.state()).pairing?.state).toBe('differs');
  });

  it('takes a session to have ended once what is on the port says nothing three times in a row, not before (#1815)', async () => {
    const { link, sockets, asked, tick, pass } = setUp();
    const ended = () => asked.filter((each) => each.method === 'sessionEnded').map((each) => each.args[0]);
    const silent = async () => {
      tick();
      sockets.at(-1)!.open();
      pass(PAIRED_WITHIN);
      expect(sockets.at(-1)!.closed()).toBe(true);
      await settle();
    };
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    sockets[0].drop();
    // An af-mcp held up, as the computer wakes, and there after all.
    await silent();
    await silent();
    tick();
    expect(await pair(sockets.at(-1)!, CODE, 'one')).toBe(true);
    sockets.at(-1)!.drop();
    await silent();
    await silent();
    expect(ended()).toEqual([]);
    await silent();
    expect(ended()).toEqual(['one']);
  });

  it('says that the browser refused the page also after nothing answered for a while (WL10, #1465)', async () => {
    const { link, sockets, pass, block } = setUp();
    await link.set(true, []);
    pass(UNANSWERED_AFTER);
    expect((await link.state()).pairing?.state).toBe('unanswered');
    block();
    sockets.at(-1)!.drop();
    await settle();
    expect((await link.state()).pairing?.state).toBe('blocked');
  });

  it('pairs once af-mcp proves the code, then answers its calls on the core and tells the page', async () => {
    const { link, sockets, asked } = setUp();
    let changes = 0;
    const filed: AgentFiled[] = [];
    await link.listen(
      () => void (changes += 1),
      (what) => void filed.push(what),
    );
    await link.set(true, ['Codex']);
    expect(asked[0]).toEqual({ method: 'set', args: [true, ['Codex']] });
    expect(await pair(sockets[0], CODE)).toBe(true);
    const state = await link.state();
    expect(state.pairing?.state).toBe('connected');
    expect(state.listening).toBe(true);
    const call = { tool: 'file_finding', arguments: {}, client: 'claude-code', title: 'Claude Code', session: 'af-mcp-1', at: 1 };
    sockets[0].say(call);
    await expect.poll(() => sockets[0].sent.length).toBe(3);
    const reply = asked.find((each) => each.method === 'reply');
    expect(reply?.args[1]).toBe(JSON.stringify(call));
    expect(String(reply?.args[0])).toMatch(/^web-[0-9a-f]{16}$/);
    expect(JSON.parse(sockets[0].sent[2])).toEqual({ reply: 'answer', answer: { echo: 'file_finding' } });
    expect(filed).toEqual([{ client: 'Claude Code', kind: 'finding', id: 'F1', node: 'G1' }]);
    expect(changes).toBeGreaterThan(1);
    // The page reloaded keeps its code for this tab: a link made again dials with it.
    const again = setUp();
    again.kept.set('assurance-forge.agents.pairing.v1', 'ZZZZ4TXD9PWRH2FB3NCE6V8GJA');
    expect((await again.link.set(true, [])).pairing?.code).toBe('ZZZZ4TXD9PWRH2FB3NCE6V8GJA');
    // A code of 16 symbols kept by the version before (80 bits, #920) is not dialled with: a new one is made.
    const before = setUp();
    before.kept.set('assurance-forge.agents.pairing.v1', 'ZZZZ4TXD9PWRH2FB');
    expect((await before.link.set(true, [])).pairing?.code).toBe(CODE);
    expect(before.kept.get('assurance-forge.agents.pairing.v1')).toBe(CODE);
  });

  it('tells the page what an agent filed though af-mcp was gone before the reply (#1815)', async () => {
    const { link, sockets, worker } = setUp();
    const filed: AgentFiled[] = [];
    let changes = 0;
    await link.listen(
      () => void (changes += 1),
      (what) => void filed.push(what),
    );
    await link.set(true, []);
    expect(await pair(sockets[0], CODE)).toBe(true);
    const reply = worker.reply;
    let done = () => undefined as void;
    worker.reply = async (instance, call) => {
      await new Promise<void>((resolve) => void (done = resolve));
      return reply(instance, call);
    };
    sockets[0].say({ tool: 'file_finding', arguments: {}, client: 'c', title: null, session: 'af-mcp-1', at: 1 });
    await settle();
    sockets[0].drop();
    const sent = sockets[0].sent.length;
    changes = 0;
    done();
    await expect.poll(() => filed.map((each) => each.id)).toEqual(['F1']);
    expect(changes).toBe(1);
    expect(sockets[0].sent).toHaveLength(sent);
  });

  it('tells the page what an agent filed also where the reply cannot be sent (#1815)', async () => {
    const { link, sockets } = setUp();
    const filed: AgentFiled[] = [];
    await link.listen(
      () => undefined,
      (what) => void filed.push(what),
    );
    await link.set(true, []);
    expect(await pair(sockets[0], CODE)).toBe(true);
    sockets[0].socket.send = () => {
      throw new Error('not sent');
    };
    sockets[0].say({ tool: 'file_finding', arguments: {}, client: 'c', title: null, session: 'af-mcp-1', at: 1 });
    await expect.poll(() => sockets[0].closed()).toBe(true);
    expect(filed.map((each) => each.id)).toEqual(['F1']);
  });

  it('judges no connection by the proof of one that is gone (#1815)', async () => {
    const { link, sockets, asked, tick } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    sockets[0].drop();
    // The proofs of the next dial take their time, one right and one not, and it is gone before they are looked at.
    for (const theirs of ['wrong', 'right']) {
      tick();
      const gone = sockets.at(-1)!;
      gone.open();
      const hello = JSON.parse(gone.sent[0]) as { pair: { page: string } };
      const given = theirs === 'right' ? await proof(CODE, 'af-mcp', hello.pair.page, 'bb') : 'of another code';
      const sign = crypto.subtle.sign.bind(crypto.subtle);
      let go = () => undefined as void;
      const held = new Promise<void>((resolve) => void (go = resolve));
      const slow = vi.spyOn(crypto.subtle, 'sign');
      // The right one is held at the page's own proof, which follows.
      if (theirs === 'right') slow.mockImplementationOnce(sign);
      slow.mockImplementationOnce(async (...of) => {
        await held;
        return sign(...of);
      });
      gone.say({ challenge: { mcp: 'bb', proof: given } });
      await vi.waitFor(() => expect(slow).toHaveBeenCalledTimes(theirs === 'right' ? 2 : 1));
      slow.mockRestore();
      gone.drop();
      tick();
      expect(await pair(sockets.at(-1)!, CODE, 'one')).toBe(true);
      go();
      await settle();
      expect((await link.state()).pairing).toEqual({ code: CODE, state: 'connected', refused: null });
      expect(gone.sent).toHaveLength(1);
      expect(asked.filter((each) => each.method === 'sessionEnded')).toEqual([]);
      sockets.at(-1)!.drop();
    }
  });

  it('lets go of a program that does not pair in time, dials on, and takes an old refusal back (#1815, WL4)', async () => {
    for (const half of [false, true]) {
      const { link, sockets, pass, tick } = setUp();
      const shown = async () => (await link.state()).pairing;
      await link.set(true, []);
      sockets[0].open();
      sockets[0].say({ refused: { code: 'AF-MCP-020' } });
      await vi.waitFor(() => expect(sockets[0].closed()).toBe(true));
      // Taken, and nothing said, or af-mcp's proof and then nothing.
      for (let gone = DIAL_EVERY; gone < UNANSWERED_AFTER; gone += PAIRED_WITHIN + DIAL_EVERY) {
        tick();
        const taken = sockets.at(-1)!;
        expect((await shown())?.refused).toBe('AF-MCP-020');
        taken.open();
        if (half) {
          const hello = JSON.parse(taken.sent[0]) as { pair: { page: string } };
          taken.say({ challenge: { mcp: 'bb', proof: await proof(CODE, 'af-mcp', hello.pair.page, 'bb') } });
          await vi.waitFor(() => expect(taken.sent).toHaveLength(2));
        }
        pass(PAIRED_WITHIN - 1);
        expect(taken.closed()).toBe(false);
        pass(1);
        expect(taken.closed()).toBe(true);
      }
      pass(UNANSWERED_AFTER - 5 * (PAIRED_WITHIN + DIAL_EVERY));
      expect(await shown()).toEqual({ code: CODE, state: 'unanswered', refused: null });
      tick();
      expect(await pair(sockets.at(-1)!, CODE)).toBe(true);
      // Paired, it is not let go.
      pass(2 * PAIRED_WITHIN);
      expect((await shown())?.state).toBe('connected');
    }
  });

  it('waits a minute anew from the code copied, a refusal shown (#1815)', async () => {
    const { link, sockets, pass } = setUp();
    await link.set(true, []);
    sockets[0].open();
    sockets[0].say({ refused: { code: 'AF-MCP-020' } });
    await vi.waitFor(() => expect(sockets[0].closed()).toBe(true));
    pass(UNANSWERED_AFTER - 1);
    link.codeCopied?.();
    pass(UNANSWERED_AFTER - 1);
    expect((await link.state()).pairing?.state).toBe('refused');
    pass(1);
    expect((await link.state()).pairing?.state).toBe('unanswered');
  });

  it('refuses a call that names another session than the one it paired with (#1815)', async () => {
    const { link, sockets, asked } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE, 'one')).toBe(true);
    const call = { tool: 'case_overview', arguments: {}, client: 'c', title: null, at: 1 };
    for (const other of [{ ...call, session: 'two' }, { ...call, session: null }, call, null]) {
      const before = sockets[0].sent.length;
      sockets[0].say(other);
      await expect.poll(() => sockets[0].sent.length).toBe(before + 1);
      expect(JSON.parse(sockets[0].sent.at(-1)!)).toEqual({ reply: 'refused', code: 'AF-MCP-011', arguments: ['session'] });
    }
    expect(asked.filter((each) => each.method === 'reply')).toEqual([]);
    // The connection stays: af-mcp's own calls go on.
    sockets[0].say({ ...call, session: 'one' });
    await expect.poll(() => asked.filter((each) => each.method === 'reply').length).toBe(1);
  });

  it('takes an old refusal back once nothing refuses it for a minute (#1815)', async () => {
    const { link, sockets, tick } = setUp();
    const shown = async () => (await link.state()).pairing;
    await link.set(true, []);
    // Refused at each dial, for longer than the wait: it stays, as it is still so.
    for (let at = 0; at * DIAL_EVERY <= UNANSWERED_AFTER + DIAL_EVERY; at += 1) {
      sockets.at(-1)!.open();
      sockets.at(-1)!.say({ refused: { code: 'AF-MCP-020' } });
      await vi.waitFor(() => expect(sockets.at(-1)!.closed()).toBe(true), { interval: 1 });
      expect((await shown())?.refused).toBe('AF-MCP-020');
      tick();
    }
    // Nothing there any more.
    for (let at = 1; at * DIAL_EVERY < UNANSWERED_AFTER; at += 1) {
      expect((await shown())?.state).toBe('refused');
      sockets.at(-1)!.drop();
      tick();
    }
    expect(await shown()).toEqual({ code: CODE, state: 'unanswered', refused: null });
  });

  it('proves nothing to a program that cannot prove the code first', async () => {
    const { link, sockets } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], 'ANOTHERC0DE000000000000000')).toBe(false);
    // Its hello only: no proof was sent, and the connection is closed.
    expect(sockets[0].sent).toHaveLength(1);
    expect(sockets[0].closed()).toBe(true);
    expect((await link.state()).pairing).toEqual({ code: CODE, state: 'refused', refused: 'AF-MCP-021' });
  });

  it('says that af-mcp is another version when its first message is none it knows, dials on, and takes it back (#1465)', async () => {
    for (const words of [{ challenge: { version: 2, mcp: 'bb' } }, { hello: 'there' }, 'text', null]) {
      const { link, sockets, tick } = setUp();
      const shown = async () => (await link.state()).pairing?.state;
      await link.set(true, []);
      sockets[0].open();
      sockets[0].say(words);
      await expect.poll(shown).toBe('differs');
      expect(sockets[0].closed()).toBe(true);
      // Its hello only: nothing is proved to it.
      expect(sockets[0].sent).toHaveLength(1);
      tick();
      expect(sockets).toHaveLength(2);
      expect(await pair(sockets[1], CODE)).toBe(true);
      expect(await shown()).toBe('connected');
    }
  });

  it('says so of an af-mcp that leaves without a word twice, not once, and waits again once nothing listens (#1465)', async () => {
    const { link, sockets, tick, pass } = setUp();
    const shown = async () => (await link.state()).pairing?.state;
    await link.set(true, []);
    sockets[0].open();
    sockets[0].drop();
    expect(await shown()).toBe('dialing');
    // Not in a row where nothing listened in between, nor where Agents was turned off and on.
    tick();
    sockets.at(-1)!.drop();
    tick();
    sockets.at(-1)!.open();
    sockets.at(-1)!.drop();
    expect(await shown()).toBe('dialing');
    await link.set(false, []);
    await link.set(true, []);
    sockets.at(-1)!.open();
    sockets.at(-1)!.drop();
    expect(await shown()).toBe('dialing');
    tick();
    sockets.at(-1)!.open();
    sockets.at(-1)!.drop();
    expect(await shown()).toBe('differs');
    // Longer than the wait for an answer: it is still what the user is told.
    for (let at = 0; at < 40; at += 1) {
      tick();
      sockets.at(-1)!.open();
      sockets.at(-1)!.drop();
    }
    expect(await shown()).toBe('differs');
    tick();
    sockets.at(-1)!.drop();
    expect(await shown()).toBe('dialing');
    pass(UNANSWERED_AFTER);
    expect(await shown()).toBe('unanswered');
  });

  it('says why af-mcp refused it, and dials again', async () => {
    const { link, sockets, tick } = setUp();
    await link.set(true, []);
    sockets[0].open();
    sockets[0].say({ refused: { code: 'AF-MCP-022' } });
    await expect.poll(async () => (await link.state()).pairing?.refused).toBe('AF-MCP-022');
    tick();
    expect(sockets).toHaveLength(2);
    // Paired after all: what it says follows.
    expect(await pair(sockets[1], CODE)).toBe(true);
    expect((await link.state()).pairing).toEqual({ code: CODE, state: 'connected', refused: null });
    // af-mcp gone: dialling again.
    sockets[1].drop();
    expect((await link.state()).pairing?.state).toBe('dialing');
    expect((await link.state()).listening).toBe(false);
  });

  it('says when the browser refuses the page local network access (WL10)', async () => {
    const { link, sockets, block } = setUp();
    await link.set(true, []);
    block();
    sockets[0].drop();
    await expect.poll(async () => (await link.state()).pairing?.state).toBe('blocked');
  });

  it('tells the worker the request, the selection and the case’s name, and the page a case changed only while on', async () => {
    const { link, asked } = setUp();
    let changes = 0;
    await link.listen(
      () => void (changes += 1),
      () => undefined,
    );
    link.caseChanged();
    expect(changes).toBe(0);
    await link.set(true, []);
    link.caseChanged();
    expect(changes).toBeGreaterThan(0);
    await link.tell(null, 'G1', 'case.sacm');
    expect(asked.at(-1)).toEqual({ method: 'tell', args: [null, 'G1', 'case.sacm'] });
  });

  it('tells the worker the library’s patterns, for an agent’s patterns and pattern (#900)', async () => {
    const { link, asked } = setUp();
    const patterns = [{ source: 'shipped', name: 'a.sacm', text: '<xmi/>' }];
    await link.tellPatterns(patterns);
    expect(asked.at(-1)).toEqual({ method: 'tellPatterns', args: [patterns] });
  });

  it('gives the worker whether the user included the library, and their stopping it (#900)', async () => {
    const { link, asked } = setUp();
    await link.answer('A1', 'once', true);
    expect(asked.at(-1)).toEqual({ method: 'answer', args: ['A1', 'once', true] });
    await link.answer('A2', 'whileOpen', false);
    expect(asked.at(-1)).toEqual({ method: 'answer', args: ['A2', 'whileOpen', false] });
    await link.withdrawLibrary('claude-code');
    expect(asked.at(-1)).toEqual({ method: 'withdrawLibrary', args: ['claude-code'] });
  });

  it('takes a client withdrawn from the setting a new worker is given (#1280)', () => {
    expect(settingWithout([true, ['claude-code', 'codex']], 'claude-code')).toEqual([true, ['codex']]);
    expect(settingWithout([false, ['codex']], 'claude-code')).toEqual([false, ['codex']]);
    expect(settingWithout(undefined, 'claude-code')).toBeUndefined();
  });

  it('gives the worker Always withdrawn from a client and reads the agents again, on or off (#1280)', async () => {
    const { link, asked, worker } = setUp();
    let always = ['claude-code'];
    worker.withdrawAlways = async (client) => {
      asked.push({ method: 'withdrawAlways', args: [client] });
      always = always.filter((name) => name !== client);
    };
    worker.state = async (on, listening, failed) => ({ ...NONE, on, listening, failed, always });
    const state = await link.withdrawAlways('claude-code');
    expect(asked.at(-1)).toEqual({ method: 'withdrawAlways', args: ['claude-code'] });
    expect(state.always).toEqual([]);
  });

  it('gives the worker the cap on findings and reads the agents again, a question it answered gone at once (#1151)', async () => {
    const { link, asked, worker } = setUp();
    let waiting = [{ id: 'A1', client: 'claude-code', title: null, need: 'moreFindings' as const, filed: 50, batch: 50 }];
    worker.setFindingsCap = async (cap) => {
      asked.push({ method: 'setFindingsCap', args: [cap] });
      waiting = [];
    };
    worker.state = async (on, listening, failed) => ({ ...NONE, on, listening, failed, asks: waiting });
    const state = await link.setFindingsCap(60);
    expect(asked.at(-1)).toEqual({ method: 'setFindingsCap', args: [60] });
    expect(state.asks).toEqual([]);
  });

  it('turned off, sends the worker no call af-mcp makes after, even while the worker takes the setting', async () => {
    const { link, sockets, asked, worker } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE)).toBe(true);
    // The worker takes a while to take the setting, as it does behind a long call.
    worker.set = () => new Promise((done) => setTimeout(done, 50));
    const off = link.set(false, []);
    sockets[0].say({ tool: 'case_overview', arguments: {}, client: 'c', title: null, session: 'af-mcp-1', at: 1 });
    await off;
    await settle();
    expect(asked.filter((each) => each.method === 'reply')).toEqual([]);
    expect(sockets[0].closed()).toBe(true);
  });

  it('says it is not paired once it ends a paired connection itself', async () => {
    const { link, sockets, worker } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE)).toBe(true);
    // The core's worker is gone: the call cannot be answered, and the connection is ended.
    worker.reply = async () => {
      throw new Error(WORKER_DISPOSED);
    };
    sockets[0].say({ tool: 'status', arguments: {}, client: 'c', title: null, session: 'af-mcp-1', at: 1 });
    await expect.poll(() => sockets[0].closed()).toBe(true);
    const state = await link.state();
    expect(state.pairing?.state).toBe('dialing');
    expect(state.listening).toBe(false);
  });

  it('refuses every call with AF-MCP-047 once the core trapped, and keeps the connection (#1154)', async () => {
    // As the desktop and af-mcp refuse once a panic poisoned the core (#1144):
    // the agent is told Assurance Forge stopped, not that the page went away.
    const { link, sockets, worker } = setUp();
    await link.set(true, []);
    expect(await pair(sockets[0], CODE)).toBe(true);
    worker.reply = async () => {
      throw new Error(POISONED);
    };
    const stopped = { reply: 'refused', code: 'AF-MCP-047', arguments: ['application'] };
    for (const tool of ['status', 'case_overview']) {
      const before = sockets[0].sent.length;
      sockets[0].say({ tool, arguments: {}, client: 'c', title: null, session: 'af-mcp-1', at: 1 });
      await expect.poll(() => sockets[0].sent.length).toBe(before + 1);
      expect(JSON.parse(sockets[0].sent.at(-1)!)).toEqual(stopped);
    }
    expect(sockets[0].closed()).toBe(false);
    expect(sockets).toHaveLength(1);
    expect((await link.state()).pairing?.state).toBe('connected');
  });
});
