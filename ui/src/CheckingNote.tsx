// "Checking…" above a derived answer being made again (RS10, checking.ts):
// shown once it has taken 300 ms. Not announced: it comes after every edit,
// and saying it each time would be noise. An action that waits for it has it
// as its reason, which DATUM says where that action has the focus (#1241).

import type { Freshness } from './checking';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function CheckingNote({ freshness, t }: { freshness: Freshness; t: T }) {
  if (freshness !== 'checking') return null;
  return (
    <p className="af-checking-note datum-meta" data-testid="checking-note">
      {t('checking')}
    </p>
  );
}

/**
 * The note in a bar, whose room is always there, so that its coming and
 * going moves nothing beside or under it at any width (#1258): drawn unseen
 * and unheard while there is nothing to say.
 */
export function CheckingSlot({ freshness, t }: { freshness: Freshness; t: T }) {
  const on = freshness === 'checking';
  return (
    <p className="af-checking-note af-checking-slot datum-meta" data-idle={on ? undefined : ''} data-testid={on ? 'checking-note' : undefined}>
      {t('checking')}
    </p>
  );
}

/** The class that dims an answer being checked, beside `className`. */
export function checkingClass(freshness: Freshness, className = ''): string {
  return freshness === 'checking' ? `${className} af-checking`.trim() : className;
}
