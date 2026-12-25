// @vitest-environment happy-dom
//
// Element Properties of a line of the architecture view (#1684), and what
// it says while the details of a selection are awaited, or there are none:
// never "Nothing is selected.". The browser checks, against the core, are in
// e2e/architecture.spec.ts.

import { act, type ComponentProps } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Core, DiagramAt } from '../core/Core';
import { useDetails } from '../document/reads';
import { translate, type MessageKey } from '../i18n/messages';
import { ElementProperties, type Details } from './ElementProperties';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const t = (key: MessageKey, values?: Record<string, string | number>) => translate('en', key, values);
const edge = { relationship: 'm1->m2', from: 'm1', to: 'm2' };
const LINE = 'm1->m2 m1 m2';
const EMPTY = 'Nothing is selected.';

const details: Details = {
  type: 'moduleLine',
  edge,
  line: {
    id: 'm1->m2',
    from: { id: 'm1', identifier: 'Vehicle', interfaces: [] },
    to: { id: 'm2', identifier: 'Braking', interfaces: ['BrakingInterface', 'BackupInterface'] },
    forward: 'composite',
    backward: 'supportedBy',
  },
};

let host: HTMLElement;
let root: Root;
beforeEach(() => {
  host = document.body.appendChild(document.createElement('div'));
  root = createRoot(host);
});
afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function Panel({ details, selected }: { details: Details | null; selected: string | null }) {
  return <ElementProperties {...({ details, selected, t, language: 'en' } as unknown as ComponentProps<typeof ElementProperties>)} />;
}
const text = (id: string) => host.querySelector(`[data-testid="${id}"]`)?.textContent;

describe('a line of the architecture view (#1684)', () => {
  it('says what runs each way, and the interfaces it goes through', () => {
    act(() => root.render(<Panel details={details} selected={LINE} />));
    expect(text('connection')).toBe('TypeSupported by and in context ofFromVehicleToBraking');
    expect(text('connection-back')).toBe('TypeSupported byFromBrakingToVehicle');
    expect(text('line-interfaces')).toBe('BrakingBrakingInterface, BackupInterface');
  });

  it('is inert once another is selected, until its details come (#737)', () => {
    act(() => root.render(<Panel details={details} selected="m1->m3 m1 m3" />));
    expect(host.querySelector<HTMLElement>('[data-testid="module-line-properties"]')!.inert).toBe(true);
  });
});

describe('"Nothing is selected."', () => {
  it('is said when nothing is, never while something is', async () => {
    let answer: (line: null) => void = () => {};
    let fail: () => void = () => {};
    const core = {
      moduleLine: () =>
        new Promise<null>((resolve, reject) => {
          answer = resolve;
          fail = () => reject(new Error('core-serialize'));
        }),
    } as unknown as Core;
    const diagram = { revision: 1, architecture: true, diagram: { nodes: [], edges: [edge] } } as unknown as DiagramAt;
    function Shown({ selected }: { selected: string | null }) {
      return <Panel details={useDetails(core, selected, diagram)} selected={selected} />;
    }
    act(() => root.render(<Shown selected={null} />));
    expect(host.textContent).toBe(EMPTY);
    act(() => root.render(<Shown selected={LINE} />));
    expect(host.textContent).toBe('');
    await act(async () => answer(null));
    expect(host.textContent).toBe('No properties to show.');
    // A read that failed is not an answer that there is nothing.
    act(() => root.render(<Shown selected={null} />));
    act(() => root.render(<Shown selected={LINE} />));
    await act(async () => fail());
    expect(host.textContent).toBe('The properties could not be read.');
  });
});
