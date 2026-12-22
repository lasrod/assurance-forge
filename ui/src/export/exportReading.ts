// What readers of an interactive page can see (X4 of
// docs/roadmap/diagram-export.md), as the export dialog's checkboxes leave
// it: kept per user in this browser, as the panels are, never in a file.
// Descriptions, the glossary and the modules are on unless turned off; the
// SACM details, and evidence locations, problems and review findings (X7,
// DX15 and DX16), are off unless turned on. Modules are offered only for a
// case of more than one module.

import type { PageReading } from '../core/Core';

const KEY = 'assurance-forge.export-page-reading.v1';

export const DEFAULT_READING: PageReading = { descriptions: true, glossary: true, modules: true, sacm: false, evidence: false, problems: false, findings: false };

/** A stored choice, checked: each field a boolean, else its default. */
export function readReading(value: unknown): PageReading {
  const stored = typeof value === 'object' && value !== null ? (value as Record<string, unknown>) : {};
  const pick = (key: keyof PageReading) => (typeof stored[key] === 'boolean' ? (stored[key] as boolean) : DEFAULT_READING[key]);
  return {
    descriptions: pick('descriptions'),
    glossary: pick('glossary'),
    modules: pick('modules'),
    sacm: pick('sacm'),
    evidence: pick('evidence'),
    problems: pick('problems'),
    findings: pick('findings'),
  };
}

export function loadReading(): PageReading {
  try {
    const stored = localStorage.getItem(KEY);
    if (stored !== null) return readReading(JSON.parse(stored));
  } catch {
    // No storage, or something unreadable in it: the defaults.
  }
  return DEFAULT_READING;
}

export function saveReading(reading: PageReading) {
  try {
    localStorage.setItem(KEY, JSON.stringify(reading));
  } catch {
    // Storage is a convenience.
  }
}

/** What the export asks for: modules only where the case has more than one, so they can be offered. */
export function asked(reading: PageReading, modules: number): PageReading {
  return { ...reading, modules: modules > 1 && reading.modules };
}
