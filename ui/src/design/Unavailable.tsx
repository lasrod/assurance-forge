// Stand-ins for DATUM's Button and Checkbox with `unavailable` and its
// reason, until DATUM has them (UT4 of docs/roadmap/ui-text.md). DATUM's
// Button has `unavailable` with no reason shown, and its Checkbox has
// `disabled` only. An unavailable control looks unavailable, stays in the
// Tab order and is announced as unavailable (aria-disabled), and says why on
// hover, on focus and when it is clicked or pressed. When DATUM has them,
// this file goes and index.ts exports DATUM's in its place.
//
// Available or not, each is the same element: one that becomes unavailable
// while it has the focus keeps it.

import { Button as DatumButton, Checkbox as DatumCheckbox, type ButtonProps as DatumButtonProps } from '@assurance-forge/datum-react';
import { useCallback, useEffect, useId, useRef, type ComponentPropsWithRef, type FocusEvent, type MouseEvent, type ReactNode, type Ref, type RefObject } from 'react';
import { focusVisible, TipBubble, useTip } from './tip';

/** Sets a ref the caller gave, a function or an object. */
function setRef<T>(ref: Ref<T> | undefined, node: T | null) {
  if (typeof ref === 'function') ref(node);
  else if (ref) ref.current = node;
}

/** Joins ids for `aria-describedby`. */
function described(...ids: (string | undefined)[]) {
  return ids.filter(Boolean).join(' ') || undefined;
}

/**
 * Why a control is unavailable, shown beside `anchor` on hover, on keyboard
 * focus and on a click while `explained`, and given as its description.
 */
function useReason(anchor: RefObject<HTMLElement | null>, explained: boolean) {
  const bubble = useRef<HTMLSpanElement>(null);
  const tip = useTip(anchor, bubble);
  const id = useId();
  const { close } = tip;
  // Available again, or with no reason: nothing to say.
  useEffect(() => {
    if (!explained) close();
  }, [explained, close]);
  return {
    tip,
    bubble,
    id,
    onFocus: (event: FocusEvent<HTMLElement>) => {
      if (explained && focusVisible(event.currentTarget)) tip.focus(true);
    },
    onBlur: () => {
      tip.focus(false);
      tip.close();
    },
    /** A click shows why; it does nothing else. */
    onClick: (event: MouseEvent) => {
      event.preventDefault();
      if (explained) tip.pin();
    },
  };
}

function Reason({ reason, anchor, state }: { reason: string; anchor: RefObject<HTMLElement | null>; state: ReturnType<typeof useReason> }) {
  return (
    <TipBubble open={state.tip.open} anchor={anchor} bubble={state.bubble} id={state.id} onPointerEnter={state.tip.onTip} onPointerLeave={state.tip.leave}>
      {reason}
    </TipBubble>
  );
}

export type ButtonProps = DatumButtonProps & {
  /** Why it is `unavailable`: shown on hover, on focus and on a click, and read after its name. */
  reason?: string;
};

/** DATUM's Button; `unavailable` with a `reason` says why. */
export function Button({ reason, ...props }: ButtonProps) {
  const explained = props.unavailable === true && !!reason;
  const own = useRef<HTMLButtonElement>(null);
  const state = useReason(own, explained);
  const { ref, onClickCapture, onFocus, onBlur, onPointerEnter, onPointerLeave, 'aria-describedby': describedBy } = props;
  // Kept from one render to the next: a new one would be called with null
  // at each, and the tip placed while it is.
  const both = useCallback(
    (node: HTMLButtonElement | null) => {
      own.current = node;
      setRef(ref, node);
    },
    [ref],
  );
  return (
    <>
      <DatumButton
        {...props}
        ref={both}
        aria-describedby={explained ? described(describedBy, state.id) : describedBy}
        onClickCapture={(event) => {
          onClickCapture?.(event);
          if (explained) state.onClick(event);
        }}
        onFocus={(event) => {
          state.onFocus(event);
          onFocus?.(event);
        }}
        onBlur={(event) => {
          state.onBlur();
          onBlur?.(event);
        }}
        onPointerEnter={(event) => {
          if (explained) state.tip.enter(event);
          onPointerEnter?.(event);
        }}
        onPointerLeave={(event) => {
          state.tip.leave(event);
          onPointerLeave?.(event);
        }}
      />
      {explained && <Reason reason={reason} anchor={own} state={state} />}
    </>
  );
}

export type CheckboxProps = Omit<ComponentPropsWithRef<'input'>, 'type'> & {
  label: ReactNode;
  indeterminate?: boolean;
  /** There, but not available now (aria-disabled): it stays in the Tab order, and clicking it changes nothing. */
  unavailable?: boolean;
  /** Why it is `unavailable`: shown on hover, on focus and on a click, and read after its name. */
  reason?: string;
  /** A `HelpTip` after the label, beside it rather than in it, so it does not join the checkbox's name. */
  toggletip?: ReactNode;
};

/** DATUM's Checkbox; `unavailable` with a `reason` says why. */
export function Checkbox({ unavailable = false, reason, ...props }: CheckboxProps) {
  const explained = unavailable && !!reason;
  // The label is what the pointer is on: the tip is placed by it.
  const label = useRef<HTMLElement | null>(null);
  const state = useReason(label, explained);
  const { ref, onChange, onClickCapture, onFocus, onBlur, 'aria-describedby': describedBy, 'aria-disabled': ariaDisabled } = props;
  // Kept from one render to the next: a new one would be called with null
  // at each, and the tip placed while it is.
  const both = useCallback(
    (node: HTMLInputElement | null) => {
      label.current = node?.closest('label') ?? null;
      setRef(ref, node);
    },
    [ref],
  );
  // DATUM's Checkbox takes no props for its label: the pointer is heard there.
  const { enter, leave } = state.tip;
  useEffect(() => {
    const element = label.current;
    if (!element || !explained) return;
    element.addEventListener('pointerenter', enter);
    element.addEventListener('pointerleave', leave);
    return () => {
      element.removeEventListener('pointerenter', enter);
      element.removeEventListener('pointerleave', leave);
    };
  }, [explained, enter, leave]);
  return (
    <>
      <DatumCheckbox
        {...props}
        ref={both}
        aria-disabled={unavailable ? true : ariaDisabled}
        aria-describedby={explained ? described(describedBy, state.id) : describedBy}
        // Unavailable, a click does not change it.
        onChange={unavailable ? () => undefined : onChange}
        onClickCapture={(event) => {
          onClickCapture?.(event);
          if (unavailable) state.onClick(event);
        }}
        onFocus={(event) => {
          state.onFocus(event);
          onFocus?.(event);
        }}
        onBlur={(event) => {
          state.onBlur();
          onBlur?.(event);
        }}
      />
      {explained && <Reason reason={reason!} anchor={label} state={state} />}
    </>
  );
}
