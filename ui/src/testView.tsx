// A second view of the centre, for the browser tests alone
// (e2e/centre-views.spec.ts): main.tsx lists it only in their build, at
// `?views=test`. It keeps a count, and shows how often it asked the core.

import { useEffect, useState } from 'react';
import { Button } from './design';
import type { CentreView, CentreViewProps } from './shared/centreView';

function TestView({ core, shown, version, title, outline, showElement }: CentreViewProps) {
  const [count, setCount] = useState(0);
  const [asked, setAsked] = useState(0);
  useEffect(() => {
    if (!shown) return;
    void core.overview().then(() => setAsked((now) => now + 1));
  }, [core, shown, version]);
  if (!shown) return null;
  const last = outline[outline.length - 1];
  return (
    <section className="af-overview" aria-label="Test view" data-testid="test-view" data-asked={asked}>
      <h2>{title}</h2>
      <Button onClick={() => setCount((now) => now + 1)}>Count {count}</Button>
      <Button onClick={() => showElement(last.id)}>Show the last</Button>
    </section>
  );
}

export const testView: CentreView = {
  id: 'test',
  words: { en: { viewName: 'Test view' }, ja: { viewName: 'テスト' } },
  // For a pattern too, unlike the overview.
  offered: ({ copy }) => !copy,
  Component: TestView,
};
