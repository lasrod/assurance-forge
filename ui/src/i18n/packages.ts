// A SACM package class in words. The core sends the class's name, such as
// `ArgumentPackageInterface`; a class this does not know is shown by that name.

import type { MessageKey } from './messages';

const BASES: Record<string, MessageKey> = {
  AssuranceCasePackage: 'pkgAssuranceCase',
  ArgumentPackage: 'pkgArgument',
  ArtifactPackage: 'pkgArtifact',
  TerminologyPackage: 'pkgTerminology',
};

type T = (key: MessageKey, values?: Record<string, string | number>) => string;

export function packageKind(sacmClass: string, t: T, opens = false, holdsModules = false, confidence = false): string {
  // An argument package's binding the view draws is a contract module (R30;
  // GSN v3 1:4.7); one it keeps out (R15) is called by its class.
  if (sacmClass === 'ArgumentPackageBinding' && opens) return t('pkgContract');
  // An argument package that holds argument packages is a module of modules
  // (MX21 a): with no argument, or with one too, as a file may mix them.
  // That word comes before a confidence module's: the modules it holds are
  // what its row is for, and their own rows say which are confidence ones.
  if (sacmClass === 'ArgumentPackage' && holdsModules) return t(opens ? 'pkgArgumentModules' : 'pkgModules');
  // A confidence module (A11 of the ACP plan): its top goals all are
  // confidence arguments, which the core derives from the ACPs.
  if (sacmClass === 'ArgumentPackage' && confidence) return t('pkgConfidence');
  for (const [suffix, form] of [
    ['Interface', 'pkgInterface'],
    ['Binding', 'pkgBinding'],
    ['', null],
  ] as const) {
    if (!sacmClass.endsWith(suffix)) continue;
    const base = BASES[sacmClass.slice(0, sacmClass.length - suffix.length)];
    if (base) return form ? t(form, { kind: t(base) }) : t(base);
  }
  return sacmClass;
}
