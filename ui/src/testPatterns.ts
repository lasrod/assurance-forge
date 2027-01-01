// A further pattern, as an application ships its own, for the browser tests
// alone (e2e/patterns-library.spec.ts): main.tsx gives it only in their
// build, at `?patterns=test`. It is the shipped one under another name.

import type { FurtherPatterns } from './patterns/shipped';

export const testPatterns: FurtherPatterns = async () => {
  const { default: text } = await import('./patterns/argument-over-each-item.sacm?raw');
  return [
    {
      name: 'further.sacm',
      text: text.replace('<name content="Argument over each item" />', '<name content="Further pattern" />').replace('"argument-over-each-item"', '"further-pattern"'),
    },
  ];
};
