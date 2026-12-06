// The words an exported diagram holds (docs/roadmap/diagram-export.md): its
// title, its description and the notice of its faces, as templates the core
// fills. File ▸ Export gives them in the interface's language; the website's
// files (X6, ui/website/files.mjs) take them in English from here too, so
// what the website shows is what the application exports.
//
// Only types are imported, so Node runs this file as it is (type stripping),
// without the interface's dependencies.

import type { ExportWords } from '../core/Core';
import type { MessageKey } from '../i18n/messages';

type T = (key: MessageKey) => string;

/** The words of an export, each `t` of its message. */
export function exportWords(t: T): ExportWords {
  return {
    caseTitle: t('exportSvgCaseTitle'),
    moduleTitle: t('exportSvgModuleTitle'),
    caseArchitectureTitle: t('exportSvgCaseArchitectureTitle'),
    moduleArchitectureTitle: t('exportSvgModuleArchitectureTitle'),
    architectureDescription: t('exportSvgArchitectureDescription'),
    description: t('exportSvgDescription'),
    unnamedCase: t('exportSvgUnnamedCase'),
    unnamedModule: t('exportSvgUnnamedModule'),
    notice: t('exportSvgNotice'),
    fragmentTitle: t('exportSplitFragmentTitle'),
    separator: t('exportSplitSeparator'),
  };
}
