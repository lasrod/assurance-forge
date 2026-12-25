// A second view of the centre, for the browser tests alone
// (e2e/centre-views.spec.ts): main.tsx lists it only in their build, at
// `?views=test`. It keeps a count, and shows how often it asked the core.

import { useEffect, useImperativeHandle, useState } from 'react';
import { Button } from './design';
import type { CentreView, CentreViewProps } from './shared/centreView';

function TestView({ core, shown, actions, show, version, title, outline, showElement }: CentreViewProps) {
  const [count, setCount] = useState(0);
  const [asked, setAsked] = useState(0);
  useEffect(() => {
    if (!shown) return;
    void core.overview().then(() => setAsked((now) => now + 1));
  }, [core, shown, version]);
  useImperativeHandle(actions, () => ({
    count: () => {
      setCount((now) => now + 1);
      show();
    },
  }));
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
  entries: [{ menu: 'review', action: 'count', words: { en: { name: 'Count Once More', notOffered: 'Not in a copy.' }, ja: { name: '数える', notOffered: '写しには使えません。' } } }],
  Component: TestView,
};
