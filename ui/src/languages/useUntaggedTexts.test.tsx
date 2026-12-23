// @vitest-environment happy-dom
//
// The count for Edit ▸ Set language of untagged texts… (#1195, #1219): made
// when asked for, once for each revision, never by a revision coming; an
// answer overtaken by a later revision's never shown over it; and asked
// again after a failure. The browser check is in e2e/untagged.spec.ts.

import { act } from 'react';
import { createRoot, type Root } from 'react-dom/client';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { Core, UntaggedTexts } from '../core/Core';
import { useUntaggedTexts } from '../document/reads';

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

const counted = (revision: number, texts: number): UntaggedTexts => ({ revision, texts, tagged: 0, left: 0, held: [], refusal: null });

let root: Root;
let asked: Array<{ answer: (value: UntaggedTexts) => void; fail: () => void }>;
let core: Core;
let hook: ReturnType<typeof useUntaggedTexts>;

function Page({ revision }: { revision: number }) {
  hook = useUntaggedTexts(core, { revision } as Parameters<typeof useUntaggedTexts>[1]);
  return null;
}

const show = (revision: number) => act(() => root.render(<Page revision={revision} />));
const ask = () => act(() => hook[1]());

beforeEach(() => {
  asked = [];
  core = {
    untaggedTexts: () => new Promise<UntaggedTexts>((answer, fail) => asked.push({ answer, fail: () => fail(new Error('gone')) })),
  } as unknown as Core;
  root = createRoot(document.createElement('div'));
});

afterEach(() => act(() => root.unmount()));

describe('the count of the texts with no language', () => {
  it('is made when asked for, once for each revision', async () => {
    show(1);
    show(2);
    expect(asked).toHaveLength(0);
    ask();
    ask();
    expect(asked).toHaveLength(1);
    expect(hook[0]).toBeNull();
    await act(async () => asked[0].answer(counted(2, 4)));
    expect(hook[0]?.texts).toBe(4);
    // Another revision: not known until asked again.
    show(3);
    expect(hook[0]).toBeNull();
    expect(asked).toHaveLength(1);
  });

  it('is not put back by an answer a later revision overtook', async () => {
    show(1);
    ask();
    show(2);
    ask();
    await act(async () => asked[1].answer(counted(2, 4)));
    await act(async () => asked[0].answer(counted(1, 5)));
    expect(hook[0]?.texts).toBe(4);
  });

  it('is asked again after a failure', async () => {
    show(1);
    ask();
    await act(async () => asked[0].fail());
    ask();
    expect(asked).toHaveLength(2);
  });
});
