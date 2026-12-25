// The switch of the language the case's texts are shown in, at the top of
// Element Properties (#1454), Pattern Properties and the Glossary's detail
// (#1570), where it stays as they scroll.

import { useEffect, useId, useRef } from 'react';
import type { EditLanguages } from '../core/Core';
import { HelpTip, PropertyGrid, SegmentedRow } from '../design';
import type { MessageKey } from '../i18n/messages';
import { LANGUAGE_SHORTCUT } from '../shell/shortcuts';
import { nameOptions } from '../properties/LanguageFields';
import { switched, tagOf, type LanguageSide, type LanguageView } from './languageView';

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

/** What the panel scrolls in: its own body, or the workspace round it where the window is low and narrow. */
function scrollerOf(element: HTMLElement): HTMLElement | null {
  for (let at = element.parentElement; at; at = at.parentElement) {
    if (at.scrollHeight > at.clientHeight && /auto|scroll/.test(getComputedStyle(at).overflowY)) return at;
  }
  return null;
}

export function LanguageSwitch({ view, languages, t, 'data-testid': testId = 'language-switch' }: { view: LanguageView; languages: EditLanguages; t: T; 'data-testid'?: string }) {
  const name = useId();
  const keyId = useId();
  const bar = useRef<HTMLDivElement>(null);
  const drawn = switched(languages);
  // What takes the focus is never left under the switch (WCAG 2.4.11). The
  // fields' scroll margin does it, except in WebKit, which takes a field
  // covered by the switch as in view and does not scroll to it. Not for a
  // press of the pointer, which would move what is pressed away from under it.
  useEffect(() => {
    // The fields the switch is over: what is beside them, as the Glossary's list, is never under it.
    const panel = bar.current?.parentElement;
    if (!drawn || !panel) return;
    let pressed = false;
    const press = () => {
      pressed = true;
    };
    const release = () => {
      pressed = false;
    };
    const clear = (event: FocusEvent) => {
      const at = event.target;
      if (pressed || !bar.current || !(at instanceof HTMLElement) || bar.current.contains(at)) return;
      if (!(bar.current.compareDocumentPosition(at) & Node.DOCUMENT_POSITION_FOLLOWING)) return;
      const under = bar.current.getBoundingClientRect().bottom - at.getBoundingClientRect().top;
      const scroller = under > 0 ? scrollerOf(bar.current) : null;
      if (scroller) scroller.scrollTop -= under + 4;
    };
    panel.addEventListener('focusin', clear);
    window.addEventListener('pointerdown', press, true);
    window.addEventListener('pointerup', release, true);
    window.addEventListener('pointercancel', release, true);
    return () => {
      panel.removeEventListener('focusin', clear);
      window.removeEventListener('pointerdown', press, true);
      window.removeEventListener('pointerup', release, true);
      window.removeEventListener('pointercancel', release, true);
    };
  }, [drawn]);
  if (!drawn) return null;
  const sides: LanguageSide[] = ['english', 'second'];
  const named = nameOptions(
    sides.map((side) => tagOf(side, languages)),
    languages.interface,
    t,
  );
  return (
    <div className="af-language-switch" ref={bar} data-testid={testId}>
      <PropertyGrid>
        <SegmentedRow<LanguageSide>
          legend={t('language')}
          toggletip={<HelpTip label={t('languageSwitchAbout')} text={t('languageSwitchTip')} data-testid={`${testId}-tip`} />}
          name={name}
          options={sides.map((side, at) => ({ value: side, label: named[at].label, accessibleName: named[at].accessibleName }))}
          value={view.on}
          onChange={view.choose}
          aria-describedby={keyId}
        />
      </PropertyGrid>
      {/* The key that does the same from anywhere (#1690), listed in Help ▸ Keyboard Shortcuts…. */}
      <span className="af-language-key" id={keyId}>
        <span className="af-visually-hidden">{t('shortcutBefore')} </span>
        <kbd>{LANGUAGE_SHORTCUT}</kbd>
      </span>
    </div>
  );
}
