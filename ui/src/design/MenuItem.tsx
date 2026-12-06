// A stand-in for an unavailable menu item that says why when it is chosen
// (UT5 of docs/roadmap/ui-text.md). DATUM's MenuItem shows an unavailable
// item's reason as a standing note under its name, and choosing the item
// does nothing; DATUM does not yet have an item that reports being chosen.
// When it has, this file goes and index.ts exports DATUM's in its place.
//
// The item is DATUM's, unavailable (aria-disabled, in the arrow-key order).
// Its reason is its description, read after its name; chosen (a click, Enter
// or Space) the reason shows beside the item, the menu staying open, and is
// said politely to a screen reader; it shows on hover too. Escape, a press
// elsewhere and the focus moving to another item close it: Escape closes a
// reason chosen alone, the menu staying, and one shown on hover with the
// menu. One is open at a time, a toggletip's or an unavailable control's
// reason included.
//
// An option of a MenuSection with `selection`, which DATUM would leave out
// of reach with `disabled`, may be unavailable here, in reach with its
// reason, where the section reports nothing (a line's Multiplicity: its
// choices come through the menu's `onAction`, which never hears an
// unavailable item); a section's `onSelectionChange` would hear it.

import { MenuItem as DatumMenuItem } from '@assurance-forge/datum-react';
import { useEffect, useId, useLayoutEffect, useRef, useState, type ComponentProps, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { placeBeside, TipBubble, useTip, type Placer } from './tip';

type DatumMenuItemProps = ComponentProps<typeof DatumMenuItem>;

export type MenuItemProps = Omit<DatumMenuItemProps, 'note'> & {
  /**
   * Why it is `unavailable`: a phrase of a few words, shown beside the item
   * when it is chosen or the pointer rests on it, and read after its name.
   */
  reason?: string;
};

/** The roles a menu item has: a command, a radio choice or a checkbox. */
const ITEM = '[role="menuitem"], [role="menuitemradio"], [role="menuitemcheckbox"]';

/** Beside the menu, level with the item: the menu is the popup the item is in. */
const besideMenu: Placer = (from, size, room) => {
  const menu = from.closest('.datum-popover') ?? from;
  return placeBeside(from.getBoundingClientRect(), menu.getBoundingClientRect(), size, room);
};

/** DATUM's MenuItem; `unavailable` with a `reason` says why when chosen. */
export function MenuItem({ reason, children, textValue, ...props }: MenuItemProps) {
  const explained = props.unavailable === true && !!reason;
  return (
    <DatumMenuItem {...props} textValue={textValue ?? (typeof children === 'string' ? children : undefined)}>
      {explained ? <Reasoned reason={reason}>{children}</Reasoned> : children}
    </DatumMenuItem>
  );
}

/**
 * The item's label, and its reason: found from the label, the item is the
 * menu item around it, which DATUM draws; the reason and the live region go
 * in the menu's popup, outside the item's name and inside what the menu
 * keeps open and readable.
 */
function Reasoned({ reason, children }: { reason: string; children: ReactNode }) {
  const label = useRef<HTMLSpanElement>(null);
  const item = useRef<HTMLElement | null>(null);
  const bubble = useRef<HTMLSpanElement>(null);
  const [popup, setPopup] = useState<HTMLElement | null>(null);
  const [said, setSaid] = useState('');
  const id = useId();
  // Escape closes a reason chosen, and the menu stays; one shown on hover
  // lets it close the menu.
  const tip = useTip(item, bubble, 'pinned');
  const { pin, close, enter, leave } = tip;

  useLayoutEffect(() => {
    item.current = label.current?.closest<HTMLElement>(ITEM) ?? null;
    setPopup(item.current?.closest<HTMLElement>('.datum-popover') ?? null);
  }, []);

  // Its description, after any DATUM gives it (a shortcut's).
  useEffect(() => {
    const element = item.current;
    if (!element || !popup) return;
    const own = (element.getAttribute('aria-describedby') ?? '').split(' ').filter((each) => each && each !== id);
    element.setAttribute('aria-describedby', [...own, id].join(' '));
    return () => {
      const left = (element.getAttribute('aria-describedby') ?? '').split(' ').filter((each) => each && each !== id);
      if (left.length > 0) element.setAttribute('aria-describedby', left.join(' '));
      else element.removeAttribute('aria-describedby');
    };
  }, [id, popup]);

  // Chosen, it says why; the pointer resting on it, too. The item's own
  // events, heard before the menu's: DATUM drops the choice of an
  // unavailable item, and keeps the menu open.
  useEffect(() => {
    const element = item.current;
    if (!element) return;
    let frame = 0;
    const choose = () => {
      pin();
      // Said again at each choice: emptied first, so the same words are news.
      setSaid('');
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => setSaid(reason));
    };
    const onClick = () => choose();
    const onKey = (event: KeyboardEvent) => {
      if ((event.key === 'Enter' || event.key === ' ') && !event.repeat && !event.isComposing) choose();
    };
    // The focus going to another item: the reason is of this one.
    const onBlur = () => {
      close();
      setSaid('');
    };
    element.addEventListener('click', onClick);
    element.addEventListener('keydown', onKey);
    element.addEventListener('focusout', onBlur);
    element.addEventListener('pointerenter', enter);
    element.addEventListener('pointerleave', leave);
    return () => {
      cancelAnimationFrame(frame);
      element.removeEventListener('click', onClick);
      element.removeEventListener('keydown', onKey);
      element.removeEventListener('focusout', onBlur);
      element.removeEventListener('pointerenter', enter);
      element.removeEventListener('pointerleave', leave);
    };
  }, [reason, pin, close, enter, leave, popup]);

  useEffect(() => {
    if (!tip.open) setSaid('');
  }, [tip.open]);

  return (
    <>
      <span ref={label}>{children}</span>
      {popup &&
        createPortal(
          <>
            <TipBubble open={tip.open} anchor={item} bubble={bubble} id={id} place={besideMenu} silent onPointerEnter={tip.onTip} onPointerLeave={leave} data-testid="menu-reason">
              {reason}
            </TipBubble>
            <span className="datum-visually-hidden" aria-live="polite" data-testid="menu-reason-said">
              {said}
            </span>
          </>,
          popup,
        )}
    </>
  );
}
