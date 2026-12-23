// The switch of the language Element Properties shows its texts in (#1454),
// at the top of the panel, where it stays as the panel scrolls.

import { useEffect, useId, useRef } from 'react';
import type { EditLanguages } from '../core/Core';
import { FieldLabelRow, HelpTip, SegmentedControl } from '../design';
import type { MessageKey } from '../i18n/messages';
import { nameOptions } from '../properties/LanguageFields';
import { switched, tagOf, type LanguageSide, type LanguageView } from './languageView';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function LanguageSwitch({ view, languages, t }: { view: LanguageView; languages: EditLanguages; t: T }) {
  const name = useId();
  const bar = useRef<HTMLDivElement>(null);
  const drawn = switched(languages);
  // What takes the focus is never left under the switch (WCAG 2.4.11).
  // The panel's scroll padding does it, except in WebKit, which takes a
  // field covered by the switch as in view and does not scroll to it.
  useEffect(() => {
    const panel = bar.current?.closest<HTMLElement>('.datum-panel-body');
    if (!drawn || !panel) return;
    const clear = (event: FocusEvent) => {
      const at = event.target;
      if (!bar.current || !(at instanceof HTMLElement) || bar.current.contains(at)) return;
      const under = bar.current.getBoundingClientRect().bottom - at.getBoundingClientRect().top;
      if (under > 0) panel.scrollTop -= under + 4;
    };
    panel.addEventListener('focusin', clear);
    return () => panel.removeEventListener('focusin', clear);
  }, [drawn]);
  if (!drawn) return null;
  const sides: LanguageSide[] = ['english', 'second'];
  const named = nameOptions(
    sides.map((side) => tagOf(side, languages)),
    languages.interface,
    t,
  );
  return (
    <div className="af-language-switch" ref={bar} data-testid="language-switch">
      {/* DATUM's control draws its legend above the choices: the word beside them is ours, and the group keeps its name. */}
      <FieldLabelRow>
        <span className="af-text-label" aria-hidden="true">
          {t('language')}
        </span>
        <HelpTip label={t('languageSwitchAbout')} text={t('languageSwitchTip')} data-testid="language-switch-tip" />
      </FieldLabelRow>
      <SegmentedControl<LanguageSide>
        legend={t('language')}
        name={name}
        options={sides.map((side, at) => ({ value: side, label: named[at].label, accessibleName: named[at].accessibleName }))}
        value={view.on}
        onChange={view.choose}
      />
    </div>
  );
}
