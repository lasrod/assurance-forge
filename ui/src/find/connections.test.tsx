import { describe, expect, it, vi } from 'vitest';

import type { FindConnection, FindConnections } from '../core/Core';
import { connectionAt, Connections, endOf, shownBy } from './connections';

const to = (id: string): FindConnection => ({ to: { type: 'element', id, kind: 'goal', identifier: id.toUpperCase(), name: null, nameLanguage: null, statement: null, statementLanguage: null, module: { id: 'm', identifier: 'M' }, pattern: null }, line: null, isDefeated: false, isLineDefeated: false });
const settled = () => new Promise((done) => setTimeout(done));

describe('the connections of a result', () => {
  it('are asked for once for an answer, and again for the next', async () => {
    const all: FindConnections[] = [{ relation: 'supports', to: [to('g1')] }];
    const ask = vi.fn(() => Promise.resolve(all));
    const connections = new Connections(ask);
    const told = vi.fn();
    connections.subscribe(told);
    const [one, other] = [{}, {}];
    expect(connections.read(one, 'g2')).toBeNull();
    expect(connections.read(one, 'g2')).toBeNull();
    // Nothing is asked while a menu is drawn.
    expect(ask).not.toHaveBeenCalled();
    await settled();
    expect(connections.read(one, 'g2')).toBe(all);
    expect(ask).toHaveBeenCalledTimes(1);
    expect(told).toHaveBeenCalledTimes(1);
    expect(connections.read(other, 'g2')).toBeNull();
    await settled();
    expect(ask).toHaveBeenCalledTimes(2);
  });

  it('of an answer gone by are never given for the one after it', async () => {
    const waiting: ((value: FindConnections[]) => void)[] = [];
    const connections = new Connections(() => new Promise((done) => waiting.push(done)));
    const [one, other] = [{}, {}];
    connections.read(one, 'g2');
    await settled();
    connections.read(other, 'g2');
    await settled();
    waiting[0]!([{ relation: 'supports', to: [to('old')] }]);
    await settled();
    expect(connections.read(other, 'g2')).toBeNull();
  });

  it('that failed are asked for again', async () => {
    const ask = vi.fn(() => Promise.reject(new Error('no')));
    const connections = new Connections(ask);
    connections.read(1, 'g2');
    await settled();
    expect(connections.read(1, 'g2')).toBeNull();
    await settled();
    expect(ask).toHaveBeenCalledTimes(2);
  });

  it('are found by their item, and opened as what they are', () => {
    const all: FindConnections[] = [{ relation: 'supports', to: [to('g1'), to('g3')] }];
    expect(connectionAt(all, 'supports:1')).toBe(all[0]!.to[1]);
    expect(connectionAt(all, 'supports:')).toBeNull();
    expect(connectionAt(all, 'supports:9')).toBeNull();
    expect(connectionAt(null, 'supports:0')).toBeNull();
    expect(shownBy(to('g1'))).toMatchObject({ kind: 'goal', id: 'g1', module: { id: 'm' } });
    expect(shownBy({ ...to('g1'), to: { type: 'module', id: 'm2', identifier: 'M2' } })).toMatchObject({ kind: 'caseModule', id: 'm2' });
    expect(shownBy({ ...to('g1'), to: { type: 'document', name: 'TR-114', language: null, version: null, date: null } })).toBeNull();
  });

  it('call an address by its end', () => {
    expect(endOf('https://example.org/a/b/main.md#test-7')).toBe('main.md#test-7');
    expect(endOf('https://example.org/')).toBe('example.org');
    expect(endOf('reports\\TR-114.pdf')).toBe('TR-114.pdf');
    expect(endOf('')).toBe('');
  });
});
