// Keeps the focused control where it is on the screen when what is above it
// in the overview grows or shrinks, as an agent's suggestion does (#1552).
// The browser's own scroll anchoring holds what is at the top of the view,
// not what the person is in, and WebKit has none.

import { Component } from 'react';

interface Props {
  /** What is shown, by identity: only another of these is held against. */
  shown: readonly unknown[];
}

/** The focused control, then all it scrolls in, from the inside out to the overview: each with its top. */
type Held = readonly { box: Element; top: number }[];

const topOf = (box: Element) => box.getBoundingClientRect().top;

/** A list shown whole scrolls by itself, within the overview. */
function scrollersOf(control: Element): Element[] {
  const view = control.closest('.af-overview');
  const found: Element[] = [];
  for (let box = control.parentElement; view && box && box !== view; box = box.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(box).overflowY)) found.push(box);
  }
  return view ? [...found, view] : [];
}

/** A class, as only one is asked before the page changes. */
export class SteadyFocus extends Component<Props> {
  override getSnapshotBeforeUpdate({ shown }: Props): Held | null {
    const control = document.activeElement;
    if (!control || shown.every((each, index) => each === this.props.shown[index])) return null;
    const scrollers = scrollersOf(control);
    const at = control.getBoundingClientRect();
    // Out of sight, it is not what the person looks at.
    const seen = scrollers.every((box) => {
      const view = box.getBoundingClientRect();
      return at.bottom > view.top && at.top < view.bottom;
    });
    return seen && scrollers.length > 0 ? [control, ...scrollers].map((box) => ({ box, top: topOf(box) })) : null;
  }

  override componentDidUpdate(_props: Props, _state: unknown, held: Held | null) {
    if (!held || document.activeElement !== held[0]?.box) return;
    // Each scrolls by what moved within it, so that a list that moved itself is held by what it is in.
    held.slice(1).forEach(({ box, top }, index) => {
      const inner = held[index]!;
      box.scrollTop += topOf(inner.box) - topOf(box) - (inner.top - top);
    });
  }

  override render() {
    return null;
  }
}
