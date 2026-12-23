import { Button, Popover, StatusBarButton } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How long the page stays once the case is closed for a reload: a file just saved is a download the browser has yet to take. */
export const RELOAD_AFTER_MS = 1000;

/**
 * The status bar's notice that the site has a new version (#1568): what a
 * reload does, and Reload, on a click. Never by itself, and said once,
 * politely. `open`: a case is open, which a reload closes.
 */
export function NewVersion({ available, open, t, onReload }: { available: boolean; open: boolean; t: T; onReload: () => void }) {
  return (
    <>
      {/* In the page before its text, as a live region must be. */}
      <span className="af-visually-hidden" aria-live="polite" data-testid="new-version-announced">
        {available ? t('newVersion') : ''}
      </span>
      {available && (
        <Popover label={t('aboutNewVersion')} placement="top" trigger={<StatusBarButton data-testid="new-version">{t('newVersion')}</StatusBarButton>}>
          {(close) => (
            <div className="af-status-popup" data-testid="new-version-popup">
              <p>{t('newVersionText')}</p>
              {open && <p>{t('newVersionCloses')}</p>}
              <Button
                onClick={() => {
                  close();
                  onReload();
                }}
                data-testid="new-version-reload"
              >
                {t('startupReload')}
              </Button>
            </div>
          )}
        </Popover>
      )}
    </>
  );
}
