// Keeps the focused control where it is on the screen when what is above it
// in the overview grows or shrinks, as an agent's suggestion does (#1552).
// The browser's own scroll anchoring holds what is at the top of the view,
// not what the person is in, and WebKit has none.

import { Component } from 'react';

interface Props {
  /** What is shown, by identity: only another of these is held against. */
  shown: readonly unknown[];
}

interface Held {
  control: Element;
  view: Element;
  top: number;
}

const topOf = (control: Element) => control.getBoundingClientRect().top;

/** A class, as only one is asked before the page changes. */
export class SteadyFocus extends Component<Props> {
  override getSnapshotBeforeUpdate({ shown }: Props): Held | null {
    if (shown.every((each, index) => each === this.props.shown[index])) return null;
    const control = document.activeElement;
    const view = control?.closest('.af-overview');
    if (!control || !view) return null;
    const [at, seen] = [control.getBoundingClientRect(), view.getBoundingClientRect()];
    // Out of sight, it is not what the person looks at.
    return at.bottom > seen.top && at.top < seen.bottom ? { control, view, top: at.top } : null;
  }

  override componentDidUpdate(_props: Props, _state: unknown, held: Held | null) {
    if (held && document.activeElement === held.control) held.view.scrollTop += topOf(held.control) - held.top;
  }

  override render() {
    return null;
  }
}
