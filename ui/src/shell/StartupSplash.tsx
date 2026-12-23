// The startup splash (#1110): the shield, the name and the start's progress
// over the whole window, from the first paint until the application is
// ready. index.html draws the same splash before any script runs (its
// styles are src/design/splash.css, its words public/splash.js's); this takes over
// on the first render, in the same place with the same classes, so nothing
// the eye sees changes, and it shows the bytes of the core and the faces
// as they arrive (startProgress.ts), then "Starting…" while the core
// compiles and starts. After a while with no progress it offers a reload;
// if the start fails, it says so and offers one. Once the application is
// ready it fades out (at once with reduced motion) and the page under it,
// inert until then, takes over.

import { useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore, type TransitionEvent } from 'react';
import { BrandMark } from './BrandMark';
import { Button, ProgressBar } from '../design';
import type { Language, MessageKey } from '../i18n/messages';
import { percent, phase, stallDelay, stalled as stalledAt, type StartProgress, type StartSnapshot } from '../core/startProgress';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * How long the splash waits for its fade to end before it goes all the
 * same: the fade's length is the stylesheet's (DATUM's layout duration,
 * src/design/splash.css), and its end is heard, but an end may never come
 * (a transition the browser skips, a hidden tab).
 */
export const SPLASH_FADE_FALLBACK_MS = 1000;
/** The splash index.html draws before any script runs. */
export const STATIC_SPLASH_ID = 'af-splash';

/** Why the start failed, as the page's state says (useDocument.ts). */
export interface StartFailure {
  code: string;
  detail: string;
}

/** What the splash shows. */
export interface SplashView {
  phase: 'loading' | 'starting' | 'failed';
  label: string;
  /** The percentage, or null where the bar has no measure (and once failed, when there is no bar). */
  value: number | null;
  /** The line under the bar: why it failed, or that nothing moves. */
  detail: string | null;
  /** Whether Reload is offered. */
  reload: boolean;
}

/** The error line for a start that failed: the core's download (`failure` null), a face, or the core. */
function failureDetail(failure: StartFailure | null, t: T): string {
  if (failure === null) return t('startupDownloadFailed');
  if (failure.code === 'font-missing') return t('startupFontMissing');
  if (failure.code === 'font-unreadable') return t('startupFontUnreadable', { face: failure.detail });
  return t('startupCoreFailed');
}

/** What the splash shows of `snapshot`, the page's `failure` and whether the start has `stalled`. */
export function splashView(snapshot: StartSnapshot, failure: StartFailure | null, stalled: boolean, t: T): SplashView {
  const now = failure !== null ? 'failed' : phase(snapshot);
  const value = percent(snapshot);
  // A core that could not be downloaded fails the start too, after: the download is said.
  if (now === 'failed') return { phase: now, label: t('startupFailed'), value: null, detail: failureDetail(snapshot.failed ? null : failure, t), reload: true };
  const detail = stalled ? t('startupStalled') : null;
  if (now === 'starting') return { phase: now, label: t('starting'), value: null, detail, reload: stalled };
  return { phase: now, label: t('startupLoading'), value, detail, reload: stalled };
}

/** Whether the person asked for less motion. */
function reducedMotion(): boolean {
  return typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
}

interface StartupSplashProps {
  progress: StartProgress;
  /** The application is ready: the welcome page, or a case on its way, is under the splash. */
  ready: boolean;
  failure: StartFailure | null;
  t: T;
  language: Language;
  /** The theme chosen, or undefined for the system's. */
  theme: 'light' | 'dark' | undefined;
  /** The page under the splash, inert and busy while it is up; `#root` in the application. */
  page?: HTMLElement | null;
}

export function StartupSplash({ progress, ready, failure, t, language, theme, page }: StartupSplashProps) {
  const snapshot = useSyncExternalStore(progress.subscribe, progress.snapshot);
  // A start that failed stays failed: nothing under the splash can work.
  const [failed, setFailed] = useState<StartFailure | null>(null);
  if (failure !== null && failed === null) setFailed(failure);
  const shownFailure = failed ?? failure;
  const [stalled, setStalled] = useState(false);
  // The stall is counted again at each move of the start.
  useEffect(() => {
    setStalled(stalledAt(snapshot, performance.now()));
    const delay = stallDelay(snapshot, performance.now());
    if (delay === null) return;
    const timer = setTimeout(() => setStalled(true), delay);
    return () => clearTimeout(timer);
  }, [snapshot]);
  const view = splashView(snapshot, shownFailure, stalled, t);
  const leaving = ready && view.phase !== 'failed';
  const [gone, setGone] = useState(false);

  // index.html's splash goes as this one is drawn, in the same frame.
  useLayoutEffect(() => {
    document.getElementById(STATIC_SPLASH_ID)?.remove();
  }, []);

  // The page under it takes over as it starts to fade: inert and busy until then.
  useLayoutEffect(() => {
    if (!leaving || !page) return;
    page.inert = false;
    page.removeAttribute('aria-busy');
  }, [leaving, page]);

  // Gone when its fade ends; at once with reduced motion, where there is none.
  useEffect(() => {
    if (!leaving) return;
    const timer = setTimeout(() => setGone(true), reducedMotion() ? 0 : SPLASH_FADE_FALLBACK_MS);
    return () => clearTimeout(timer);
  }, [leaving]);
  const faded = (event: TransitionEvent<HTMLDivElement>) => {
    // Its own fade, not a transition of a part of it (the bar's fill).
    if (leaving && event.target === event.currentTarget) setGone(true);
  };

  // Failed, Reload is the one thing to do, and nothing else can take focus.
  const reload = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (view.phase === 'failed') reload.current?.focus();
  }, [view.phase]);

  if (gone) return null;
  // Said once per phase, never per percent; a failure is said at once.
  const said = view.phase === 'failed' ? '' : view.detail ?? view.label;
  return (
    <div
      className="af-splash"
      data-datum=""
      data-datum-theme={theme}
      lang={language}
      data-testid="startup-splash"
      data-phase={view.phase}
      data-stalled={stalled || undefined}
      data-leaving={leaving || undefined}
      aria-hidden={leaving || undefined}
      inert={leaving || undefined}
      onTransitionEnd={faded}
    >
      <div className="af-splash-block">
        <div className="af-splash-lockup">
          <BrandMark className="af-splash-mark" />
          <h1 className="af-splash-name">Assurance Forge</h1>
        </div>
        {view.phase === 'failed' ? (
          // No bar: how far the download had come is not what failed.
          <div className="af-splash-failure" data-testid="startup-failure">
            <p className="af-splash-failure-title">{view.label}</p>
            <p className="af-splash-failure-detail">{view.detail}</p>
          </div>
        ) : (
          <ProgressBar
            className="af-splash-progress"
            label={view.label}
            value={view.value ?? 0}
            indeterminate={view.value === null}
            indeterminateLabel=""
            longestValueLabel="100%"
            detail={view.detail ?? undefined}
          />
        )}
        {view.reload && (
          <Button ref={reload} className="af-splash-reload" onClick={() => location.reload()} data-testid="startup-reload">
            {t('startupReload')}
          </Button>
        )}
        <span className="af-visually-hidden" role="status" data-testid="startup-said">
          {said}
        </span>
        {/* The failure said at once: its two lines, each a sentence of its own in either language. */}
        <span className="af-visually-hidden" role="alert">
          {view.phase === 'failed' && (
            <>
              <span>{view.label}</span> <span>{view.detail}</span>
            </>
          )}
        </span>
      </div>
    </div>
  );
}
