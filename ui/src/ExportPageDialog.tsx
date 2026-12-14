// File ▸ Export ▸ Interactive Diagram… (X3 and X4 of
// docs/roadmap/diagram-export.md): what readers can see, then the interactive
// page, one HTML file made by the core with the viewer. What readers can see
// is a checkbox each, a short label and no sentence beside it (the user's rule
// of 6 December 2026), with its default, kept per user as the panels are,
// never in the file: descriptions, the glossary and the modules on, the SACM
// details off; modules offered only for a case of more than one; and evidence
// locations, problems and review findings off (X7, DX15 and DX16). A picture is
// Diagram as SVG…, beside it in the menu, and what the file is and holds is
// said in the status line once it is written (UT9 and R7 of
// docs/roadmap/ui-text.md). File ▸ Export ▸ Diagram for a Website… (X5)
// is the same dialog under its own title, beside it in the menu as the
// picture is: the website kit holds the same data, and its README says how
// it goes on a site, which the status line points to once it is written. The
// kit's page shows nothing when opened from disk, so a (?) by its title says
// that a web server must show it, and which export to open instead (#1226).
// Nothing is sent anywhere.

import { useState } from 'react';

import type { PageReading } from './core/Core';
import { Button, Checkbox, Dialog, HelpTip } from './design';
import { interactiveMenu } from './export/kitReadme';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** The checkboxes, in the order the dialog shows them, each a short label and nothing more beside it. */
const OPTIONS: { key: keyof PageReading; label: MessageKey }[] = [
  { key: 'descriptions', label: 'exportPageDescriptions' },
  { key: 'glossary', label: 'exportPageGlossary' },
  { key: 'modules', label: 'exportPageModules' },
  { key: 'sacm', label: 'exportPageSacm' },
  { key: 'evidence', label: 'exportPageEvidence' },
  { key: 'problems', label: 'exportPageProblems' },
  { key: 'findings', label: 'exportPageFindings' },
];

export function ExportPageDialog({
  t,
  kit = false,
  modules,
  kept,
  onExport,
  onClose,
}: {
  t: T;
  /** The website kit (X5), not the page. */
  kit?: boolean;
  /** How many modules (argument packages) the case has: Modules is offered for more than one. */
  modules: number;
  /** What readers could see in the last export. */
  kept: PageReading;
  /** Export the interactive page with what readers can see, to be kept. */
  onExport: (reading: PageReading) => void;
  onClose: () => void;
}) {
  const [reading, setReading] = useState<PageReading>(kept);
  const offered = OPTIONS.filter((option) => option.key !== 'modules' || modules > 1);
  return (
    <Dialog
      title={t(kit ? 'exportKitTitle' : 'exportPageTitle')}
      toggletip={kit ? <HelpTip label={t('exportKitAbout')} text={t('exportKitTip', { menu: interactiveMenu(t) })} data-testid="export-kit-tip" /> : undefined}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      className="af-export-page-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="export-page-export" onClick={() => onExport(reading)}>
            {t('exportSvgExport')}
          </Button>
        </>
      )}
    >
      <fieldset className="af-export-page-readers" data-testid="export-page-readers">
        <legend>{t('exportPageReaders')}</legend>
        {offered.map((option) => (
          <Checkbox
            key={option.key}
            label={t(option.label)}
            checked={reading[option.key]}
            data-testid={`export-page-${option.key}`}
            onChange={(event) => {
              const checked = event.target.checked;
              setReading((was) => ({ ...was, [option.key]: checked }));
            }}
          />
        ))}
      </fieldset>
    </Dialog>
  );
}
