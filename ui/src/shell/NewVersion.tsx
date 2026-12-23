import { useEffect, useRef, useState } from 'react';
import { Button, Dialog, Popover, StatusBarButton } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** How long a reload waits for the core to close the case: it may be busy with a large one, but not for ever. */
export const RELOAD_CLOSE_MS = 10_000;

/**
 * Whether `available` may be said by `region`: a live region made inert
 * behind a modal says nothing, then or after, so it waits for the modal to close.
 */
function useSaid(available: boolean, region: React.RefObject<HTMLElement | null>): boolean {
  const [said, setSaid] = useState(false);
  useEffect(() => {
    if (!available || said) return;
    const say = () => {
      if (region.current && !region.current.closest('[inert]')) setSaid(true);
    };
    say();
    const watched = new MutationObserver(say);
    watched.observe(document.body, { attributes: true, attributeFilter: ['inert'], subtree: true });
    return () => watched.disconnect();
  }, [available, region, said]);
  return available && said;
}

/**
 * The status bar's notice that the site has a new version (#1568): what a
 * reload does, and Reload, on a click. Never by itself, and said once,
 * politely. `open`: a case is open, which a reload closes.
 */
export function NewVersion({ available, open, t, onReload }: { available: boolean; open: boolean; t: T; onReload: () => void }) {
  const region = useRef<HTMLSpanElement>(null);
  const said = useSaid(available, region);
  return (
    <>
      {/* In the page before its text, as a live region must be. */}
      <span ref={region} className="af-visually-hidden" aria-live="polite" data-testid="new-version-announced">
        {said ? t('newVersion') : ''}
      </span>
      {available && (
        <Popover
          label={t('aboutNewVersion')}
          description={t(open ? 'newVersionTextOpen' : 'newVersionText')}
          placement="top"
          trigger={<StatusBarButton data-testid="new-version">{t('newVersion')}</StatusBarButton>}
        >
          {(close) => (
            <Button
              onClick={() => {
                close();
                onReload();
              }}
              data-testid="new-version-reload"
            >
              {t('startupReload')}
            </Button>
          )}
        </Popover>
      )}
    </>
  );
}

/** Asks, once a save was handed to the browser as a download, that the user sees it arrive before the page goes (#1568). */
export function ReloadDialog({ open, t, onCancel, onReload }: { open: boolean; t: T; onCancel: () => void; onReload: () => void }) {
  return (
    <Dialog
      role="alertdialog"
      title={t('reloadTitle')}
      description={t('reloadDownload')}
      open={open}
      onOpenChange={(next) => {
        if (!next) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" onClick={onReload} data-testid="reload-confirm">
            {t('startupReload')}
          </Button>
        </>
      )}
    />
  );
}
