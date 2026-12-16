// What a wheel event on the canvas does (#1303): a mouse wheel zooms about
// the pointer, a touchpad's two-finger scroll pans, and a pinch (Ctrl or ⌘
// with the wheel; a touchpad's pinch arrives so) zooms.
//
// A browser does not say which device sent a wheel event, so the device is
// judged from the event, conservatively: a mouse wheel only where its steps
// are a wheel's, and a touchpad otherwise, which pans as the canvas always
// did.
//
// - Lines or pages (`deltaMode` 1 or 2) are a mouse wheel: Firefox sends a
//   wheel's notches so, and a touchpad's scroll in pixels.
// - In pixels, a step of at least WHEEL_STEP on the vertical axis alone is a
//   wheel's notch (Chromium sends 100 px a notch on Windows and about 53 on
//   Linux, WebKitGTK, the Linux desktop's webview, 40); a touchpad's steps
//   are smaller, and rarely on one axis.
// - Within STREAM_MS of the last event, the judgement of the last one holds,
//   so a touchpad's fast flick, and the momentum after it, keep panning once
//   its first small steps have said it is a touchpad.
//
// It can misjudge: a mouse whose notches are smaller than WHEEL_STEP (on
// macOS, where the system accelerates the wheel and sends a few pixels a
// notch; a high-resolution or free-spinning wheel; Windows set to scroll one
// line a notch; a browser zoomed in far) pans as a touchpad does; a
// touchpad's flick that starts with one large, purely vertical step zooms;
// and a touchpad whose driver sends a wheel's notches (an older Windows
// driver that is not a precision touchpad's; Firefox on X11 without smooth
// scrolling) zooms where it panned, and pans only sideways or by a drag.
// Ctrl or ⌘ with the wheel zooms whatever the device.

/** The fields of a wheel event the judgement reads. */
export type WheelSample = Pick<WheelEvent, 'deltaX' | 'deltaY' | 'deltaMode' | 'ctrlKey' | 'metaKey' | 'shiftKey'>;

export type WheelDevice = 'mouse' | 'touchpad';

/** The last judgement and when its event came, in ms (an event's `timeStamp`). */
export type WheelSeen = { device: WheelDevice; at: number };

/** The smallest step, in CSS px, taken for a wheel's notch. */
export const WHEEL_STEP = 40;

/** Events closer than this, in ms, are one gesture, from one device. */
export const STREAM_MS = 200;

/** The device that sent the event, judged as above. */
export function wheelDevice(event: WheelSample, last: WheelSeen | null, at: number): WheelDevice {
  if (last && at - last.at >= 0 && at - last.at < STREAM_MS) return last.device;
  if (event.deltaMode !== 0) return 'mouse';
  return event.deltaX === 0 && Math.abs(event.deltaY) >= WHEEL_STEP ? 'mouse' : 'touchpad';
}

/**
 * What the next event is judged from, once `event` has been judged
 * `device` at `at`: that judgement, unless the event says nothing of the
 * device. A pinch, Shift, and a step on the horizontal axis alone say
 * nothing of whether the vertical steps that follow are a wheel's.
 */
export function wheelSeen(event: WheelSample, device: WheelDevice, at: number, last: WheelSeen | null): WheelSeen | null {
  return event.ctrlKey || event.metaKey || event.shiftKey || event.deltaY === 0 ? last : { device, at };
}

/**
 * What the event does: zoom by `factor` about the pointer, or pan by
 * (`dx`, `dy`) CSS px. `unit` is the CSS px of the event's `deltaMode`.
 */
export type WheelAction = { kind: 'zoom'; factor: number } | { kind: 'pan'; dx: number; dy: number };

export function wheelAction(event: WheelSample, device: WheelDevice, unit: number): WheelAction {
  // Shift and a mouse's wheel scrolls sideways, as a page does: a mouse's
  // way to pan without a drag. A wheel tilted sideways pans too.
  if (event.ctrlKey || event.metaKey || (device === 'mouse' && !event.shiftKey && event.deltaY !== 0)) {
    // At most 50 px a step: a wheel's notch zooms by about 1.65, and a
    // pinch's small steps smoothly.
    const dy = Math.max(-50, Math.min(50, event.deltaY * unit));
    return { kind: 'zoom', factor: Math.exp(-dy * 0.01) };
  }
  let dx = event.deltaX * unit;
  let dy = event.deltaY * unit;
  if (event.shiftKey && dx === 0) [dx, dy] = [dy, 0];
  return { kind: 'pan', dx: -dx, dy: -dy };
}
