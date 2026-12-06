// File ▸ Export ▸ Interactive Diagram… (X3 and X4 of
// docs/roadmap/diagram-export.md): where the diagram will go, purpose first,
// then what readers can see. A file to send or open is the interactive page,
// one HTML file made by the core with the viewer; a picture hands over to
// Diagram as SVG…. What readers can see is a checkbox each, with its default,
// kept per user as the panels are, never in the file: descriptions, the
// glossary and the modules on, the SACM details off; modules offered only for
// a case of more than one. A documentation site (the kit, X5) comes later.
// Nothing is sent anywhere.

import { useState } from 'react';

import type { PageReading } from './core/Core';
import { Button, Checkbox, Dialog, SegmentedControl } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** Where the export will go. */
export type PageUse = 'file' | 'picture';

/** The checkboxes, in the order the dialog shows them, with their words. */
const OPTIONS: { key: keyof PageReading; label: MessageKey; hint: MessageKey }[] = [
  { key: 'descriptions', label: 'exportPageDescriptions', hint: 'exportPageDescriptionsHint' },
  { key: 'glossary', label: 'exportPageGlossary', hint: 'exportPageGlossaryHint' },
  { key: 'modules', label: 'exportPageModules', hint: 'exportPageModulesHint' },
  { key: 'sacm', label: 'exportPageSacm', hint: 'exportPageSacmHint' },
];

export function ExportPageDialog({
  t,
  modules,
  kept,
  onExport,
  onPicture,
  onClose,
}: {
  t: T;
  /** How many modules (argument packages) the case has: Modules is offered for more than one. */
  modules: number;
  /** What readers could see in the last export. */
  kept: PageReading;
  /** Export the interactive page with what readers can see, to be kept. */
  onExport: (reading: PageReading) => void;
  /** Hand over to Diagram as SVG…. */
  onPicture: () => void;
  onClose: () => void;
}) {
  const [use, setUse] = useState<PageUse>('file');
  const [reading, setReading] = useState<PageReading>(kept);
  const offered = OPTIONS.filter((option) => option.key !== 'modules' || modules > 1);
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
          <Button variant="primary" data-testid="export-page-export" onClick={() => (use === 'file' ? onExport(reading) : onPicture())}>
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
        <>
          <fieldset className="af-export-page-readers" data-testid="export-page-readers">
            <legend>{t('exportPageReaders')}</legend>
            {offered.map((option) => (
              <div key={option.key} className="af-export-page-reader">
                <Checkbox
                  label={t(option.label)}
                  checked={reading[option.key]}
                  data-testid={`export-page-${option.key}`}
                  onChange={(event) => {
                    const checked = event.target.checked;
                    setReading((was) => ({ ...was, [option.key]: checked }));
                  }}
                />
                <p className="datum-meta">{t(option.hint)}</p>
              </div>
            ))}
          </fieldset>
          <p className="datum-meta" data-testid="export-page-privacy">
            {t('exportPagePrivacy')}
          </p>
        </>
      )}
    </Dialog>
  );
}
