// A second view of the centre, for the browser tests alone
// (e2e/centre-views.spec.ts): main.tsx lists it only in their build, at
// `?views=test`. It keeps a count, and shows how often it asked the core.

import { useEffect, useImperativeHandle, useState } from 'react';
import { Button } from './design';
import type { CentreView, CentreViewProps } from './shared/centreView';

function TestView({ core, shown, actions, show, version, title, outline, select, holds, showElement }: CentreViewProps) {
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
  const [held, setHeld] = useState(false);
  useEffect(() => {
    holds(held ? { name: 'the count', save: async () => (setHeld(false), true) } : null);
  }, [holds, held]);
  if (!shown) return null;
  const last = outline[outline.length - 1];
  return (
    <section className="af-overview" aria-label="Test view" data-testid="test-view" data-asked={asked}>
      <h2>{title}</h2>
      <Button onClick={() => setCount((now) => now + 1)}>Count {count}</Button>
      <Button onClick={() => showElement(last.id)}>Show the last</Button>
      <Button onClick={() => select(last.id)}>Select the last</Button>
      <Button onClick={() => select(outline[0].id)}>Select the first</Button>
      <Button onClick={() => setHeld(true)}>{held ? 'Held' : 'Hold'}</Button>
    </section>
  );
}

export const testView: CentreView = {
  id: 'test',
  words: { en: { viewName: 'Test view' }, ja: { viewName: 'テスト' } },
  agentsRead: { en: { agentsRead: '{case} and its count' }, ja: { agentsRead: '{case} とその数' } },
  // For a pattern too, unlike the overview.
  offered: ({ copy }) => !copy,
  entries: [{ menu: 'review', action: 'count', words: { en: { name: 'Count Once More', notOffered: 'Not in a copy.' }, ja: { name: '数える', notOffered: '写しには使えません。' } } }],
  Component: TestView,
};
