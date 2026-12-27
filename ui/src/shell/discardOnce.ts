// One press discards one thing (#1821, #1783). The questions asked as a case
// opens follow one another at the same place, and Discard of one is where
// Discard of the next comes: a second press meant for the first, of a double
// click or of a hand that saw nothing happen, deleted what the user had not
// seen. So the question that comes after a Discard takes no other for a
// moment, and none takes the later presses of a double click. A press is of
// the time and of the question it began in, however late it is let go of. Nor does Not
// now, which comes there too: the question would close before it is read. The
// answers a second press does not land on wait for nothing, nor does the
// keyboard: each question starts on one that loses nothing, so a key pressed
// again never reaches Discard.

import { useLayoutEffect, useRef, type MouseEvent } from 'react';

/** How long the question after a Discard takes no other, in milliseconds: longer than the double click of the systems is as they come. */
export const SETTLES = 700;

/** Whether something has been discarded in one of these questions since the page was loaded. */
let discarded = false;

/** What an answer that waits is given. */
export interface OncePressed {
  onPointerDown: () => void;
  onMouseDown: (event: MouseEvent) => void;
  onClick: (event: MouseEvent) => void;
}

/**
 * What a question's Discard does when it is pressed. `question` is what is
 * asked now, another value for each question and each row fewer; null for
 * none, when a press, as on a dialog on its way out, discards nothing. A
 * press not taken leaves the focus where it is, on the safe answer: moved to
 * Discard, the key pressed next would discard. With `discards` false it is an
 * answer that deletes nothing, which waits as Discard does and makes no other
 * wait for it.
 */
export function useDiscardOnce(question: unknown): (answer: () => void, discards?: boolean) => OncePressed {
  const drawn = useRef(-Infinity);
  useLayoutEffect(() => {
    if (question !== null && discarded) drawn.current = performance.now();
  }, [question]);
  // The press on its way: whether it began too early, and in which question.
  const began = useRef<{ early: boolean; question: unknown } | null>(null);
  const settling = () => performance.now() - drawn.current < SETTLES;
  // A press by the keyboard has no count.
  const early = (event: MouseEvent) =>
    event.detail > 1 || (event.detail === 1 && (settling() || (began.current !== null && (began.current.early || began.current.question !== question))));
  return (answer, discards = true) => ({
    // Not the mouse's, which a finger gives only as it is lifted.
    onPointerDown: () => {
      began.current = { early: settling(), question };
    },
    onMouseDown: (event) => {
      if (early(event)) event.preventDefault();
    },
    onClick: (event) => {
      const not = question === null || early(event);
      began.current = null;
      if (not) return;
      if (discards) discarded = true;
      answer();
    },
  });
}
