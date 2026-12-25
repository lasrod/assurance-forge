// The Assurance Overview as a view of the centre (#1488).

import type { CentreView } from '../shared/centreView';
import { OverviewCentre } from './OverviewCentre';
import { words } from './words';

export const overview: CentreView = {
  id: 'overview',
  words,
  // Of an argument, not of a pattern or its copy.
  offered: ({ pattern, copy }) => !pattern && !copy,
  Component: OverviewCentre,
};
