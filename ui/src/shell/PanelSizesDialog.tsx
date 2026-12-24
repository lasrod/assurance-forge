import { Button, Dialog, Minus, Plus, WorkspaceSizes, type WorkspaceLayout, type WorkspaceMeasure } from '../design';
import type { MessageKey } from '../i18n/messages';

interface PanelSizesDialogProps {
  open: boolean;
  t: (key: MessageKey, values?: Record<string, string | number>) => string;
  /** What each open dock measures, and its limits. */
  measure: WorkspaceMeasure | null;
  layout: WorkspaceLayout;
  onLayoutChange: (next: WorkspaceLayout) => void;
  onClose: () => void;
}

/**
 * View ▸ Panel Sizes… (#1295): each open dock, and each panel stacked in one,
 * made smaller or larger by a click: the way that needs no dragging
 * (WCAG 2.5.7), with targets the 8px splitters do not give (2.5.8).
 */
export function PanelSizesDialog({ open, t, measure, layout, onLayoutChange, onClose }: PanelSizesDialogProps) {
  // Each named with the way it is sized: Case Explorer and Argument Navigator
  // share a width, and Case Explorer has a height of its own. In a narrow window
  // every dock is below, whatever its id.
  const named = measure && {
    ...measure,
    docks: measure.docks.map((dock) => {
      const below = dock.id === 'bottom' || measure.tier === 'narrow';
      const name = dock.views.length > 2 ? t(below ? 'panelsLower' : 'panelsSide') : dock.name;
      return {
        ...dock,
        name: t(below ? 'panelHeight' : 'panelWidth', { name }),
        resizable: dock.resizable?.map((view) => ({ ...view, name: t('panelHeight', { name: view.name }) })),
      };
    }),
  };
  return (
    <Dialog
      title={t('panelSizesTitle')}
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      actions={(close) => (
        <Button variant="primary" onClick={close}>
          {t('close')}
        </Button>
      )}
    >
      <div data-testid="panel-sizes">
        <WorkspaceSizes
          measure={named}
          layout={layout}
          onLayoutChange={onLayoutChange}
          icons={{ smaller: <Minus />, larger: <Plus /> }}
          copy={{
            smaller: (name) => t('panelSmaller', { name }),
            larger: (name) => t('panelLarger', { name }),
            smallest: t('panelSmallest'),
            largest: t('panelLargest'),
            fitsContent: t('panelFitsContent'),
            size: (rem) => t('splitterValue', { rem }),
          }}
        />
      </div>
    </Dialog>
  );
}
