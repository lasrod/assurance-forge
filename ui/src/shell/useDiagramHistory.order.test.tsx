// @vitest-environment happy-dom
//
// The answer to Back come between another render and that render's effects
// (#2020): in WebKit one in twenty Backs was taken for a diagram opened
// anew, and Forward and the selection were lost.

import { useLayoutEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { useDiagramHistory, type DiagramOf } from './useDiagramHistory';

const diagram = (name: string): DiagramOf => ({ package: name, architecture: false });
const turn = () => new Promise((resolve) => setTimeout(resolve, 30));

afterEach(() => vi.restoreAllMocks());

describe('useDiagramHistory', () => {
  it('restores the diagram Back went to where the answer comes before the effects of the render before it', async () => {
    // Real scheduling: act would render the two together.
    vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', false);
    const pushed = vi.spyOn(window.history, 'pushState');
    const restore = vi.fn();
    let open!: (name: string) => void;
    let drawn = () => {};
    function Page() {
      const [shown, setShown] = useState(diagram('first'));
      const [, setCount] = useState(0);
      // As the page is drawn, its effects still to run.
      useLayoutEffect(() => drawn());
      open = (name) => setShown(diagram(name));
      useDiagramHistory({
        opened: 1,
        shown,
        selected: `in ${shown.package}`,
        view: null,
        isThere: () => true,
        show: async (place) => {
          await turn();
          await new Promise<void>((resolve) => {
            drawn = resolve;
            setCount((count) => count + 1);
          });
          setShown(place);
          return true;
        },
        restore,
        keys: false,
      });
      return null;
    }
    const root = createRoot(document.createElement('div'));
    root.render(<Page />);
    await turn();
    const first = window.history.state as unknown;
    open('second');
    await turn();
    expect(pushed).toHaveBeenCalledTimes(1);

    window.dispatchEvent(new PopStateEvent('popstate', { state: first }));
    await turn();
    await turn();

    expect(restore).toHaveBeenCalledTimes(1);
    expect(restore).toHaveBeenCalledWith(expect.objectContaining({ package: 'first', selected: 'in first' }));
    // Not an entry of its own: that would end Forward.
    expect(pushed).toHaveBeenCalledTimes(1);
    root.unmount();
    vi.unstubAllGlobals();
  });
});
