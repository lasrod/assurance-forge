// The Legend panel (#1320, option B): GSN's symbols, each drawn by the
// canvas's own painter from the small diagram the core lays out for it
// (af-layout's legend), with its name and one line of meaning. "In this
// case" lists the symbols the diagram shown draws, as the core reads them
// from it; "All", every symbol. The choice stays at the top while the list
// scrolls. Nothing in it selects or edits anything.

import { useEffect, useMemo, useRef, useState } from 'react';

import type { Core, DiagramAt, Legend, LegendEntry, LegendGroup, LegendSymbol } from './core/Core';
import { palette } from './canvas/DiagramCanvas';
import { draw, type Palette } from './canvas/draw';
import { measuredFamilies, SegmentedControl, watchCanvasStyle, type CanvasStyle } from './design';
import type { MessageKey } from './i18n/messages';

/** Each symbol's name and its one line of meaning, by its code: a symbol without words does not compile. */
export const SYMBOL_WORDS: Record<LegendSymbol, readonly [MessageKey, MessageKey]> = {
  goal: ['legendGoal', 'legendGoalMeaning'],
  strategy: ['legendStrategy', 'legendStrategyMeaning'],
  solution: ['legendSolution', 'legendSolutionMeaning'],
  context: ['legendContext', 'legendContextMeaning'],
  assumption: ['legendAssumption', 'legendAssumptionMeaning'],
  justification: ['legendJustification', 'legendJustificationMeaning'],
  supportedBy: ['legendSupportedBy', 'legendSupportedByMeaning'],
  inContextOf: ['legendInContextOf', 'legendInContextOfMeaning'],
  undeveloped: ['legendUndeveloped', 'legendUndevelopedMeaning'],
  uninstantiated: ['legendUninstantiated', 'legendUninstantiatedMeaning'],
  multiplicity: ['legendMultiplicity', 'legendMultiplicityMeaning'],
  optionality: ['legendOptionality', 'legendOptionalityMeaning'],
  choice: ['legendChoice', 'legendChoiceMeaning'],
  awayGoal: ['legendAwayGoal', 'legendAwayGoalMeaning'],
  awaySolution: ['legendAwaySolution', 'legendAwaySolutionMeaning'],
  awayContext: ['legendAwayContext', 'legendAwayContextMeaning'],
  awayAssumption: ['legendAwayAssumption', 'legendAwayAssumptionMeaning'],
  awayJustification: ['legendAwayJustification', 'legendAwayJustificationMeaning'],
  moduleReference: ['legendModuleReference', 'legendModuleReferenceMeaning'],
  contractReference: ['legendContractReference', 'legendContractReferenceMeaning'],
  public: ['legendPublic', 'legendPublicMeaning'],
  supportedByContract: ['legendSupportedByContract', 'legendSupportedByContractMeaning'],
  assuranceClaimPoint: ['legendAssuranceClaimPoint', 'legendAssuranceClaimPointMeaning'],
  challenge: ['legendChallenge', 'legendChallengeMeaning'],
  defeated: ['legendDefeated', 'legendDefeatedMeaning'],
};

/** Each group's heading, by its code. */
export const GROUP_WORDS: Record<LegendGroup, MessageKey> = {
  elements: 'legendGroupElements',
  relationships: 'legendGroupRelationships',
  decorators: 'legendGroupDecorators',
  modules: 'legendGroupModules',
  confidence: 'legendGroupConfidence',
};

export type LegendShown = 'case' | 'all';

/** The entries to list, grouped in the legend's order: every one, or those the diagram shown draws. */
export function legendGroups(legend: Legend, shown: LegendShown): { group: LegendGroup; entries: LegendEntry[] }[] {
  const used = new Set(legend.used);
  const groups: { group: LegendGroup; entries: LegendEntry[] }[] = [];
  for (const entry of legend.entries) {
    if (shown === 'case' && !used.has(entry.symbol)) continue;
    const last = groups.at(-1);
    if (last?.group === entry.group) last.entries.push(entry);
    else groups.push({ group: entry.group, entries: [entry] });
  }
  return groups;
}

/** The legend from the core, read again with each diagram while the panel is on. */
export function useLegend(core: Pick<Core, 'legend'> | null, diagram: DiagramAt | null, on: boolean): Legend | null {
  const [legend, setLegend] = useState<Legend | null>(null);
  useEffect(() => {
    if (!core || !on) return;
    let current = true;
    core.legend().then(
      (next) => {
        if (current) setLegend(next);
      },
      () => {
        if (current) setLegend(null);
      },
    );
    return () => {
      current = false;
    };
  }, [core, diagram, on]);
  return on ? legend : null;
}

/** A symbol's diagram, painted at 100% as the canvas paints a diagram, on the diagram's ground and without its grid. */
function SymbolPicture({ entry, style, colours }: { entry: LegendEntry; style: CanvasStyle; colours: Palette }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const { bounds } = entry.diagram;
  useEffect(() => {
    const context = canvas.current?.getContext('2d');
    if (!canvas.current || !context) return;
    const dpr = style.dpr;
    canvas.current.width = Math.round(bounds.width * dpr);
    canvas.current.height = Math.round(bounds.height * dpr);
    const viewport = { scale: 1, offsetX: -bounds.x, offsetY: -bounds.y };
    draw(context, entry.diagram, viewport, { ...colours, grid: 'transparent' }, measuredFamilies, { width: bounds.width, height: bounds.height, dpr });
  }, [entry, style, colours, bounds]);
  return <canvas ref={canvas} className="af-legend-symbol" style={{ width: bounds.width, height: bounds.height }} aria-hidden="true" />;
}

export function LegendPanel({ legend, t }: { legend: Legend | null; t: (key: MessageKey, values?: Record<string, string | number>) => string }) {
  const [shown, setShown] = useState<LegendShown>('case');
  const host = useRef<HTMLDivElement>(null);
  const [style, setStyle] = useState<CanvasStyle | null>(null);
  const colours = useMemo(() => (host.current && style ? palette(host.current, style) : null), [style]);
  useEffect(() => {
    const element = host.current;
    if (!element) return;
    const watch = watchCanvasStyle(element, setStyle);
    setStyle(watch.style);
    return () => watch.dispose();
  }, []);
  const groups = legend ? legendGroups(legend, shown) : [];
  return (
    <div className="af-legend" ref={host} data-testid="legend-panel" data-shown={shown}>
      <div className="af-legend-bar">
        <SegmentedControl<LegendShown>
          legend={t('legendShow')}
          name="legend-shown"
          options={[
            { value: 'case', label: t('legendInCase', { count: legend?.used.length ?? 0 }) },
            { value: 'all', label: t('legendAll', { count: legend?.entries.length ?? 0 }) },
          ]}
          value={shown}
          onChange={setShown}
        />
      </div>
      {legend && groups.length === 0 && <p className="datum-meta af-dock-empty">{t('legendNoneInCase')}</p>}
      {groups.map(({ group, entries }) => (
        <section key={group} className="af-legend-group" aria-labelledby={`af-legend-${group}`} data-group={group}>
          <h3 id={`af-legend-${group}`} className="af-legend-heading datum-meta">
            {t(GROUP_WORDS[group])}
          </h3>
          <ul className="af-legend-list">
            {entries.map((entry) => (
              <li key={entry.symbol} className="af-legend-entry" data-symbol={entry.symbol}>
                <span className="af-legend-picture">{style && colours && <SymbolPicture entry={entry} style={style} colours={colours} />}</span>
                <span className="af-legend-words">
                  <span className="af-legend-name">{t(SYMBOL_WORDS[entry.symbol][0])}</span>
                  <span className="af-legend-meaning">{t(SYMBOL_WORDS[entry.symbol][1])}</span>
                </span>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </div>
  );
}
