// @vitest-environment happy-dom
//
// The banner of the proposal previewed says which relationship it gives
// other premises keeps its description (#945), as an agent's answer lists
// it (#936, AF-REVIEW-042). The browser check, against the core, is in
// e2e/proposal-described.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Proposing } from '../core/Core';
import { translate, type Language, type MessageKey } from '../i18n/messages';
import { ProposalBanner } from './ProposalBanner';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const proposing = (described: string[]): Proposing => ({
  revision: 2,
  id: 'P1',
  answers: null,
  commands: 1,
  added: [],
  changed: ['G2'],
  removed: [{ id: 'G3', identifier: 'G3', kind: 'goal' }],
  described,
  after: null,
});

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement('div');
  document.body.append(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

function shown(described: string[], language: Language = 'en', why: string | null = null) {
  const t = (key: MessageKey, values?: Record<string, string | number>) => translate(language, key, values);
  act(() =>
    root.render(
      <ProposalBanner
        id="P1"
        client="Claude Code"
        why={why}
        proposing={proposing(described)}
        marked={[]}
        language={language}
        t={t}
        onClose={() => undefined}
        onShowChanges={() => undefined}
        onStep={() => undefined}
      />,
    ),
  );
  return host.querySelector('[data-testid="proposal-described"]')?.textContent ?? null;
}

describe('the banner of a proposal previewed (#945)', () => {
  it('says which relationship keeps its description, by the node it is to', () => {
    expect(shown(['G1'])).toBe('Keeps the description of the relationship to G1');
    expect(shown(['G1', 'G4'])).toBe('Keeps the descriptions of the relationships to G1, G4');
    expect(shown(['G1'], 'ja')).toBe('G1 への関係の説明を保持');
    expect(shown(['G1', 'G4'], 'ja')).toBe('G1、G4 への各関係の説明を保持');
  });

  it('says nothing when no relationship keeps one', () => {
    expect(shown([])).toBeNull();
  });
});

describe('the banner says why the proposal is proposed (AU8)', () => {
  const why = () => host.querySelector('[data-testid="proposal-why"]');
  it('in one line, whole in its title', () => {
    shown([], 'en', 'The hazard log names detection.');
    expect(why()?.textContent).toBe('Why: The hazard log names detection.');
    expect(why()?.getAttribute('title')).toBe('The hazard log names detection.');
    shown([], 'ja', 'ハザードログに検出がある。');
    expect(why()?.textContent).toBe('理由: ハザードログに検出がある。');
  });

  it('and nothing when none was given', () => {
    shown([]);
    expect(why()).toBeNull();
  });
});
