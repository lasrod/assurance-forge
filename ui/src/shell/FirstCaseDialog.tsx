// The same kettle and commands as docs/user-guide/first-case.md and
// e2e/first-case.spec.ts. Reading the guide needs no case or connection.
import { Button, Dialog } from '../design';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function FirstCaseDialog({ open, t, overview, desktop, onClose }: { open: boolean; t: T; /** The Overview's name in the language shown. */ overview: string; desktop: boolean; onClose: () => void }) {
  const menu = (item: string) => `${t('menuElement')} ▸ ${item}`;
  const add = (kind: MessageKey) => menu(t('addKind', { kind: t(kind) }));
  const steps = [
    [t('firstClaim'), t('firstClaimHow', { create: `${t('file')} ▸ ${t('newCaseMenu')}`, field: t('propertyStatement') })],
    [t('firstStrategy'), t('firstStrategyHow', { add: add('kindStrategy') })],
    [t('firstSupport'), t('firstSupportHow', { add: add('kindGoal') })],
    [t('firstEvidence'), t('firstEvidenceHow', { add: add('kindSolution'), location: t('propertyLocation'), version: t('propertyVersion') })],
    [t('firstGap'), t('firstGapHow', { add: add('kindGoal'), field: t('support'), mark: t('undeveloped') })],
    [t('firstSave'), t(desktop ? 'firstSaveDesktop' : 'firstSaveBrowser', { overview, save: `${t('file')} ▸ ${t('save')}` })],
  ];
  return (
    <Dialog
      title={t('firstCaseTitle')}
      description={t('firstCaseIntro')}
      open={open}
      className="af-first-case-dialog"
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => <Button variant="primary" onClick={close}>{t('close')}</Button>}
    >
      <ol className="af-first-case">
        {steps.map(([title, how]) => (
          <li key={title}>
            <h3 className="datum-subheading">{title}</h3>
            {how}
          </li>
        ))}
      </ol>
    </Dialog>
  );
}
