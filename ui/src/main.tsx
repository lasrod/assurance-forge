// The entry page's script: Assurance Forge with its own views and core. An
// application with others has an entry of its own that calls the same
// (docs/roadmap/interface-views.md).

import { startApplication } from './application';
import { testPatterns } from './testPatterns';
import { testView } from './testView';
import { views } from './views';
import { overview } from './overview/view';

// The browser tests add a view of their own (e2e/centre-views.spec.ts), for a
// pattern too or, as the overview is, for an argument alone.
const asked = import.meta.env.MODE === 'e2e' ? new URLSearchParams(location.search).get('views') : null;
const added = { test: [testView], argument: [{ ...testView, offered: overview.offered }] }[asked ?? ''] ?? [];
const shownViews = [...views, ...added];

// And a pattern shipped beside the application's own (e2e/patterns-library.spec.ts).
const patterns = import.meta.env.MODE === 'e2e' && new URLSearchParams(location.search).get('patterns') === 'test' ? testPatterns : undefined;

startApplication({ views: shownViews, patterns });
