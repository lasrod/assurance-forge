// Stand-ins for DATUM's Button and Checkbox with `unavailable` and its
// reason, until DATUM has them (UT4 of docs/roadmap/ui-text.md). DATUM's
// Button has `unavailable` with no reason shown, and its Checkbox has
// `disabled` only. An unavailable control looks unavailable, stays in the
// Tab order and is announced as unavailable (aria-disabled), and says why on
// hover, on focus and when it is clicked or pressed. When DATUM has them,
// this file goes and index.ts exports DATUM's in its place.

import { Button as DatumButton, Checkbox as DatumCheckbox, type ButtonProps as DatumButtonProps } from '@assurance-forge/datum-react';
import { useCallback, useId, useRef, type ComponentPropsWithRef, type FocusEvent, type MouseEvent, type PointerEvent, type ReactNode, type RefObject } from 'react';
import { focusVisible, TipBubble, useTip } from './tip';

/** Why a control is unavailable, shown beside it on hover, on focus and on a click, and given as its description. */
function useReason(anchor: RefObject<HTMLElement | null>) {
  const bubble = useRef<HTMLSpanElement>(null);
  const tip = useTip(anchor, bubble);
  const id = useId();
  return {
    tip,
    bubble,
    id,
    onFocus: (event: FocusEvent<HTMLElement>) => {
      if (focusVisible(event.currentTarget)) tip.focus(true);
    },
    onBlur: () => {
      tip.focus(false);
      tip.close();
    },
    onClick: (event: MouseEvent) => {
      // Nothing happens but the reason.
      event.preventDefault();
      tip.pin();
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

/** Joins two ids for `aria-describedby`. */
function described(...ids: (string | undefined)[]) {
  return ids.filter(Boolean).join(' ') || undefined;
}

export type ButtonProps = DatumButtonProps & {
  /** Why it is `unavailable`: shown on hover, on focus and on a click, and read after its name. */
  reason?: string;
};

/** DATUM's Button; `unavailable` with a `reason` says why. */
export function Button({ reason, ...props }: ButtonProps) {
  if (!props.unavailable || !reason) return <DatumButton {...props} />;
  return <UnavailableButton reason={reason} {...props} />;
}

function UnavailableButton({ reason, ...props }: DatumButtonProps & { reason: string }) {
  const own = useRef<HTMLButtonElement>(null);
  const state = useReason(own);
  const { ref, onFocus, onBlur, onPointerEnter, onPointerLeave, 'aria-describedby': describedBy } = props;
  // Kept from one render to the next: a new one would be called with null
  // at each, and the tip placed while it is.
  const both = useCallback(
    (node: HTMLButtonElement | null) => {
      own.current = node;
      if (typeof ref === 'function') ref(node);
      else if (ref) ref.current = node;
    },
    [ref],
  );
  return (
    <>
      <DatumButton
        {...props}
        ref={both}
        aria-describedby={described(describedBy, state.id)}
        onClickCapture={state.onClick}
        onFocus={(event) => {
          state.onFocus(event);
          onFocus?.(event);
        }}
        onBlur={(event) => {
          state.onBlur();
          onBlur?.(event);
        }}
        onPointerEnter={(event) => {
          state.tip.enter(event);
          onPointerEnter?.(event);
        }}
        onPointerLeave={(event) => {
          state.tip.leave(event);
          onPointerLeave?.(event);
        }}
      />
      <Reason reason={reason} anchor={own} state={state} />
    </>
  );
}

export type CheckboxProps = Omit<ComponentPropsWithRef<'input'>, 'type'> & {
  label: ReactNode;
  indeterminate?: boolean;
  /** There, but not available now (aria-disabled): it stays in the Tab order, and clicking it says why. */
  unavailable?: boolean;
  /** Why it is `unavailable`: shown on hover, on focus and on a click, and read after its name. */
  reason?: string;
};

/** DATUM's Checkbox; `unavailable` with a `reason` says why. */
export function Checkbox({ unavailable, reason, ...props }: CheckboxProps) {
  if (!unavailable) return <DatumCheckbox {...props} />;
  return <UnavailableCheckbox reason={reason ?? ''} {...props} />;
}

function UnavailableCheckbox({ reason, ...props }: Omit<CheckboxProps, 'unavailable'> & { reason: string }) {
  // The label is what the pointer is on: the tip is placed by it.
  const label = useRef<HTMLElement | null>(null);
  const state = useReason(label);
  const { onFocus, onBlur, onChange: _onChange, 'aria-describedby': describedBy, ...rest } = props;
  void _onChange;
  const enter = (event: PointerEvent) => state.tip.enter(event);
  const leave = (event: PointerEvent) => state.tip.leave(event);
  // Kept from one render to the next: a new one would be called with null
  // at each, and the tip, inside it, placed while it is.
  const found = useCallback((node: HTMLSpanElement | null) => {
    label.current = node?.querySelector('label') ?? null;
  }, []);
  return (
    <span
      ref={found}
      className="af-unavailable"
      onPointerEnter={enter}
      onPointerLeave={leave}
    >
      <DatumCheckbox
        {...rest}
        aria-disabled="true"
        aria-describedby={reason ? described(describedBy, state.id) : describedBy}
        // Read as it is: a click does not change it.
        onChange={() => undefined}
        onClickCapture={reason ? state.onClick : (event) => event.preventDefault()}
        onFocus={(event) => {
          if (reason) state.onFocus(event);
          onFocus?.(event);
        }}
        onBlur={(event) => {
          if (reason) state.onBlur();
          onBlur?.(event);
        }}
      />
      {reason && <Reason reason={reason} anchor={label} state={state} />}
    </span>
  );
}
