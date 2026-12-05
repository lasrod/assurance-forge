import type { PublicNarrowing } from './core/Core';
import { kindName } from './addMenu';
import { Button, Dialog } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/**
 * Asks before the first public mark of a module with no interface (W67;
 * MX16, decided by the user on 6 December 2026): the interface made for it
 * narrows the module, which from then on shares only its public elements
 * (GSN v3 §2:9.6.7), and it lists the away elements in other modules that
 * then cite what it does not publish (AF-GSN-016). With none, nothing is
 * asked: the status says the module now shares only its public elements.
 */
export function PublicDialog({
  asked,
  t,
  onConfirm,
  onCancel,
}: {
  asked: { identifier: string; narrowing: PublicNarrowing } | null;
  t: T;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const module = asked?.narrowing.module ?? '';
  const identifier = asked?.identifier ?? '';
  return (
    <Dialog
      role="alertdialog"
      title={t('publicNarrowTitle', { identifier })}
      open={asked !== null}
      onOpenChange={(open) => {
        if (!open) onCancel();
      }}
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="public-narrow-confirm" onClick={onConfirm}>
            {t('makePublic')}
          </Button>
        </>
      )}
    >
      <p>{t('publicNarrowIntro', { identifier, module })}</p>
      <ul className="af-remove-list" data-testid="public-narrow-list">
        {asked?.narrowing.affected.map((citer) => (
          <li key={citer.id}>
            <span className="af-remove-id">
              {kindName(citer.kind, t)} {t('citedByAwayCiter', { identifier: citer.identifier, module: citer.module })}
            </span>
          </li>
        ))}
      </ul>
      <p>{t('publicNarrowUndo', { module })}</p>
    </Dialog>
  );
}
