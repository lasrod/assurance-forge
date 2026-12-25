// The Assurance Overview as a view of the centre (#1488).

import type { CentreView } from '../shared/centreView';
import { OPEN_CHANGES, OverviewCentre } from './OverviewCentre';
import { openChangesWords, words } from './words';

export const overview: CentreView = {
  id: 'overview',
  words,
  // Of an argument, not of a pattern or its copy.
  offered: ({ pattern, copy }) => !pattern && !copy,
  entries: [{ menu: 'review', action: OPEN_CHANGES, words: openChangesWords }],
  Component: OverviewCentre,
};
