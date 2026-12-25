// The entry page's script: Assurance Forge with its own views and core. An
// application with others has an entry of its own that calls the same
// (docs/roadmap/interface-views.md).

import { startApplication } from './application';
import { testView } from './testView';
import { views } from './views';

// The browser tests add a view of their own (e2e/centre-views.spec.ts).
const shownViews = import.meta.env.MODE === 'e2e' && new URLSearchParams(location.search).get('views') === 'test' ? [...views, testView] : views;

startApplication({ views: shownViews });
