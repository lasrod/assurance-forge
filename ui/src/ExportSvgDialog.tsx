// File ▸ Export ▸ Diagram as SVG… (X1 of docs/roadmap/diagram-export.md):
// what to draw, the diagram shown or every module as a file of its own
// (DX6), and the look, light unless dark is chosen (DX5). The core draws
// the file from the same geometry as the canvas; the desktop then asks where
// to save it, and the browser downloads it. Nothing is sent anywhere.

import { useState } from 'react';

import type { ExportScope, ExportTheme } from './core/Core';
import { Button, Dialog, SegmentedControl } from './design';
import type { MessageKey } from './i18n/messages';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function ExportSvgDialog({
  shown,
  modules,
  t,
  onExport,
  onClose,
}: {
  /** The name of the module shown, or null for the whole case. */
  shown: string | null;
  /** How many modules (argument packages) the case has. */
  modules: number;
  t: T;
  onExport: (scope: ExportScope, theme: ExportTheme) => void;
  onClose: () => void;
}) {
  const [scope, setScope] = useState<ExportScope>('shown');
  const [theme, setTheme] = useState<ExportTheme>('light');
  return (
    <Dialog
      title={t('exportSvgTitle')}
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      className="af-export-svg-dialog"
      actions={(close) => (
        <>
          <Button onClick={close}>{t('cancel')}</Button>
          <Button variant="primary" data-testid="export-svg-export" onClick={() => onExport(scope, theme)}>
            {t('exportSvgExport')}
          </Button>
        </>
      )}
    >
      <p data-testid="export-svg-intro">{t('exportSvgIntro')}</p>
      <SegmentedControl<ExportScope>
        legend={t('exportSvgWhat')}
        showLegend
        name="export-svg-scope"
        options={[
          { value: 'shown', label: t('exportSvgShown', { name: shown ?? t('exportSvgWholeCase') }) },
          {
            value: 'modules',
            label: t('exportSvgModules', { count: modules }),
            unavailable: modules === 0 ? t('exportSvgNoModules') : undefined,
          },
        ]}
        value={scope}
        onChange={setScope}
        className="af-export-svg-scope"
      />
      {scope === 'modules' && (
        <p className="datum-meta" data-testid="export-svg-zip">
          {t('exportSvgModulesZip')}
        </p>
      )}
      <SegmentedControl<ExportTheme>
        legend={t('exportSvgLook')}
        showLegend
        name="export-svg-theme"
        options={[
          { value: 'light', label: t('themeLight') },
          { value: 'dark', label: t('themeDark') },
        ]}
        value={theme}
        onChange={setTheme}
        className="af-export-svg-theme"
      />
    </Dialog>
  );
}
