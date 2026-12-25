// The views of the centre, in the order the switch over the diagram and the
// View menu give them, before the diagram. An application with other views
// gives App another list (docs/roadmap/interface-views.md, IV2).

import { overview } from './overview/view';
import type { CentreView } from './shared/centreView';

export const views: readonly CentreView[] = [overview];
