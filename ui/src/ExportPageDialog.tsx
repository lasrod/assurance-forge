// File ▸ Export ▸ Interactive Diagram… (X3 of docs/roadmap/diagram-export.md):
// where the diagram will go, purpose first. A file to send or open is the
// interactive page, one HTML file made by the core with the viewer; a picture
// hands over to Diagram as SVG…. A documentation site (the kit, X5) and what
// readers can see (X4) come later. Nothing is sent anywhere.

import { useState } from 'react';

import { Button, Dialog, SegmentedControl } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Where the export will go. */
export type PageUse = 'file' | 'picture';

export function ExportPageDialog({
  t,
  onExport,
  onPicture,
  onClose,
}: {
  t: T;
  /** Export the interactive page. */
  onExport: () => void;
  /** Hand over to Diagram as SVG…. */
  onPicture: () => void;
  onClose: () => void;
}) {
  const [use, setUse] = useState<PageUse>('file');
  return (
    <Dialog
      title={t('exportPageTitle')}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      className="af-export-page-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="export-page-export" onClick={() => (use === 'file' ? onExport() : onPicture())}>
            {use === 'file' ? t('exportSvgExport') : t('exportPageContinue')}
          </Button>
        </>
      )}
    >
      <SegmentedControl<PageUse>
        legend={t('exportPageWhere')}
        showLegend
        name="export-page-use"
        options={[
          { value: 'file', label: t('exportPageFile') },
          { value: 'picture', label: t('exportPagePicture') },
        ]}
        value={use}
        onChange={setUse}
        className="af-export-page-use"
      />
      <p data-testid="export-page-hint">{use === 'file' ? t('exportPageFileHint') : t('exportPagePictureHint')}</p>
      {use === 'file' && (
        <p className="datum-meta" data-testid="export-page-privacy">
          {t('exportPagePrivacy')}
        </p>
      )}
    </Dialog>
  );
}
