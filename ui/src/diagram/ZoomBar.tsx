// The zoom controls the diagram's centre carries, as DATUM's diagram
// composition has them: the route that needs no drag or wheel (WCAG 2.5.7).

import { MAX_SCALE, MIN_SCALE } from '../canvas/draw';
import { Button, Maximize, Minus, Plus, QuantityField, Shapes, Tooltip, type QuantityDef } from '../design';
import type { MessageKey } from '../i18n/messages';

const ZOOM: QuantityDef = { unit: '%', displayDecimals: 0, min: MIN_SCALE * 100, max: MAX_SCALE * 100, step: 10 };

interface ZoomBarProps {
  t: (key: MessageKey) => string;
  /** The zoom as a factor, 1 at 100%, or null while nothing is drawn. */
  scale: number | null;
  onZoomBy: (factor: number) => void;
  onFit: () => void;
  step: number;
  /** The Legend panel's toggle after Fit (#1320): pressed while the panel is shown; pressing it adds or removes the panel. */
  legend?: { shown: boolean; onToggle: () => void };
}

export function ZoomBar({ t, scale, onZoomBy, onFit, step, legend }: ZoomBarProps) {
  const none = scale === null;
  const waiting = none ? t('zoomWaiting') : undefined;
  const outReason = !none && scale <= MIN_SCALE ? t('zoomMinimum') : waiting;
  const inReason = !none && scale >= MAX_SCALE ? t('zoomMaximum') : waiting;
  return (
    <div className="af-zoom-bar">
      <span className="af-zoom-bar-group">
        <Tooltip text={t('zoomOutTip')}>
          <Button variant="ghost" iconOnly icon={<Minus />} aria-label={t('zoomOut')} onClick={() => onZoomBy(1 / step)} unavailable={outReason !== undefined} reason={outReason} />
        </Tooltip>
        <QuantityField
          label={t('zoomField')}
          disabled={none}
          hideLabel
          def={ZOOM}
          value={none ? null : Math.round(scale * 100)}
          onCommit={(value) => {
            if (value !== null && scale !== null) onZoomBy(value / 100 / scale);
          }}
        />
        <Tooltip text={t('zoomInTip')}>
          <Button variant="ghost" iconOnly icon={<Plus />} aria-label={t('zoomIn')} onClick={() => onZoomBy(step)} unavailable={inReason !== undefined} reason={inReason} />
        </Tooltip>
        <Tooltip text={t('fitTip')}>
          <Button variant="ghost" iconOnly icon={<Maximize />} aria-label={t('fit')} onClick={onFit} unavailable={none} reason={waiting} />
        </Tooltip>
      </span>
      {legend && (
        // A panel's toggle, apart from the zoom's buttons. Focused as it is pressed, so focus never falls to the page
        // when it removes the panel holding it (Safari and WKWebView do not focus a button clicked).
        <span className="af-zoom-bar-group">
          <Button
            variant="ghost"
            icon={<Shapes />}
            pressed={legend.shown}
            onClick={(event) => {
              event.currentTarget.focus();
              legend.onToggle();
            }}
            data-testid="legend-toggle"
          >
            {t('legendToggle')}
          </Button>
        </span>
      )}
    </div>
  );
}
