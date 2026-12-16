import { describe, expect, it } from 'vitest';
import { toDiagram, zoomAbout } from './draw';
import { STREAM_MS, WHEEL_STEP, wheelAction, wheelDevice, wheelSeen, type WheelSample } from './wheel';

const sample = (fields: Partial<WheelSample>): WheelSample => ({
  deltaX: 0,
  deltaY: 0,
  deltaMode: 0,
  ctrlKey: false,
  metaKey: false,
  shiftKey: false,
  ...fields,
});

describe('the wheel’s device', () => {
  it('is a mouse when the steps are lines or pages, as Firefox sends a wheel’s notches', () => {
    expect(wheelDevice(sample({ deltaY: 3, deltaMode: 1 }), null, 0)).toBe('mouse');
    expect(wheelDevice(sample({ deltaY: -1, deltaMode: 2 }), null, 0)).toBe('mouse');
  });

  it('is a mouse when a step in pixels is a notch’s size on the vertical axis alone', () => {
    expect(wheelDevice(sample({ deltaY: 100 }), null, 0)).toBe('mouse');
    expect(wheelDevice(sample({ deltaY: -WHEEL_STEP }), null, 0)).toBe('mouse');
    expect(wheelDevice(sample({ deltaY: 53 }), null, 0)).toBe('mouse');
    expect(wheelDevice(sample({ deltaY: 40 }), null, 0)).toBe('mouse');
  });

  it('is a touchpad when a step in pixels is small, or on both axes', () => {
    expect(wheelDevice(sample({ deltaY: 4 }), null, 0)).toBe('touchpad');
    expect(wheelDevice(sample({ deltaY: WHEEL_STEP - 1 }), null, 0)).toBe('touchpad');
    expect(wheelDevice(sample({ deltaX: 1, deltaY: 120 }), null, 0)).toBe('touchpad');
    expect(wheelDevice(sample({ deltaX: 30 }), null, 0)).toBe('touchpad');
  });

  it('keeps the judgement of the last event within one gesture, so a touchpad’s flick keeps panning', () => {
    const touchpad = { device: 'touchpad' as const, at: 1000 };
    expect(wheelDevice(sample({ deltaY: 120 }), touchpad, 1000 + STREAM_MS - 1)).toBe('touchpad');
    expect(wheelDevice(sample({ deltaY: 120 }), touchpad, 1000 + STREAM_MS)).toBe('mouse');
    const mouse = { device: 'mouse' as const, at: 1000 };
    expect(wheelDevice(sample({ deltaY: 8 }), mouse, 1050)).toBe('mouse');
    expect(wheelDevice(sample({ deltaY: 8 }), mouse, 2000)).toBe('touchpad');
    // A clock that went back is no gesture.
    expect(wheelDevice(sample({ deltaY: 8 }), mouse, 900)).toBe('touchpad');
  });

  it('is remembered from a vertical step alone, not from a pinch, Shift or a sideways step, which say nothing of the steps that follow', () => {
    const last = { device: 'touchpad' as const, at: 1000 };
    expect(wheelSeen(sample({ deltaY: 100 }), 'mouse', 1100, last)).toEqual({ device: 'mouse', at: 1100 });
    expect(wheelSeen(sample({ deltaX: 3, deltaY: 4 }), 'touchpad', 1100, null)).toEqual({ device: 'touchpad', at: 1100 });
    expect(wheelSeen(sample({ deltaY: 100, ctrlKey: true }), 'mouse', 1100, last)).toBe(last);
    expect(wheelSeen(sample({ deltaY: 100, metaKey: true }), 'mouse', 1100, last)).toBe(last);
    expect(wheelSeen(sample({ deltaY: 100, shiftKey: true }), 'mouse', 1100, last)).toBe(last);
    expect(wheelSeen(sample({ deltaX: 100 }), 'touchpad', 1100, null)).toBeNull();
  });
});

describe('what the wheel does', () => {
  it('zooms with a mouse, in for a wheel turned away, a notch at most 1.65', () => {
    const into = wheelAction(sample({ deltaY: -100 }), 'mouse', 1);
    expect(into).toEqual({ kind: 'zoom', factor: Math.exp(0.5) });
    const out = wheelAction(sample({ deltaY: 3, deltaMode: 1 }), 'mouse', 16);
    expect(out.kind).toBe('zoom');
    expect(out.kind === 'zoom' && out.factor).toBeCloseTo(Math.exp(-0.48), 10);
  });

  it('pans with a touchpad on both axes', () => {
    expect(wheelAction(sample({ deltaX: 25, deltaY: 50 }), 'touchpad', 1)).toEqual({ kind: 'pan', dx: -25, dy: -50 });
  });

  it('zooms with Ctrl or ⌘, as a touchpad’s pinch arrives, whatever the device', () => {
    const pinch = wheelAction(sample({ deltaY: -4, ctrlKey: true }), 'touchpad', 1);
    expect(pinch.kind === 'zoom' && pinch.factor).toBeCloseTo(Math.exp(0.04), 10);
    expect(wheelAction(sample({ deltaY: 100, metaKey: true }), 'touchpad', 1)).toEqual({ kind: 'zoom', factor: Math.exp(-0.5) });
    expect(wheelAction(sample({ deltaY: 100, ctrlKey: true }), 'mouse', 1)).toEqual({ kind: 'zoom', factor: Math.exp(-0.5) });
  });

  it('pans sideways with Shift and a mouse’s wheel, and with a wheel tilted sideways', () => {
    expect(wheelAction(sample({ deltaY: 100, shiftKey: true }), 'mouse', 1)).toEqual({ kind: 'pan', dx: -100, dy: -0 });
    expect(wheelAction(sample({ deltaX: 3, deltaMode: 1 }), 'mouse', 16)).toEqual({ kind: 'pan', dx: -48, dy: -0 });
  });

  it('zooms about the pointer: the diagram point under it stays under it', () => {
    const view = { scale: 0.8, offsetX: -40, offsetY: 25 };
    const pointer = { x: 310, y: 170 };
    for (const deltaY of [-100, 100, 3]) {
      const action = wheelAction(sample({ deltaY, deltaMode: deltaY === 3 ? 1 : 0 }), 'mouse', deltaY === 3 ? 16 : 1);
      if (action.kind !== 'zoom') throw new Error('a mouse’s wheel zooms');
      const after = zoomAbout(view, action.factor, pointer.x, pointer.y);
      expect(after.scale).not.toBeCloseTo(view.scale, 3);
      const before = toDiagram(view, pointer.x, pointer.y);
      const now = toDiagram(after, pointer.x, pointer.y);
      expect(now.x).toBeCloseTo(before.x, 9);
      expect(now.y).toBeCloseTo(before.y, 9);
    }
  });
});
