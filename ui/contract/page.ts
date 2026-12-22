// The page either runtime loads: it starts the core the page of the
// application would, runs the steps, and hands what was said to the server
// it came from (run.mjs).

import type { Core, OpenedFile } from '../src/core/Core';
import type { FontBytes } from '../src/core/start';
import { membersOf, recorded, type Said, type Transcript } from './recorded';
import { run, type Runtime } from './steps';

const bytes = async (path: string) => {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
};

const hand = (path: string, body: unknown) => fetch(path, { method: 'POST', body: JSON.stringify(body) });

/** Runs the steps on the core `start` gives, and hands over what it said, or why it did not end. */
export async function page(runtime: string, start: (fonts: FontBytes) => Promise<Core>, placed: (core: Core) => Promise<OpenedFile | null>, tidy?: (core: Core) => Promise<unknown>) {
  try {
    const face = (name: string) => bytes(`/fonts/${name}.ttf`);
    const real = await start({
      sansRegular: await face('IBMPlexSans-Regular'),
      sansSemiBold: await face('IBMPlexSans-SemiBold'),
      japaneseRegular: await face('AFTestSansJP-Regular'),
      japaneseSemiBold: await face('AFTestSansJP-SemiBold'),
      monoRegular: await face('IBMPlexMono-Regular'),
    });
    const said: Said[] = [];
    // Where it has come, so that a call never answered is named.
    setInterval(() => void hand('/at', { calls: said.length, last: said.at(-1) }), 1000);
    const { core, part } = recorded(real, said);
    const asks: Runtime = { placed: () => placed(real), sample: (name) => bytes(`/samples/${name}`) };
    await run(core, part, asks);
    const transcript: Omit<Transcript, 'files'> = { runtime, members: membersOf(real), said };
    // Answered once the files saved are read and the run's own case is gone.
    await hand('/transcript', transcript);
    await tidy?.(real);
    await hand('/done', {});
  } catch (error) {
    await hand('/failed', { runtime, error: String(error), stack: error instanceof Error ? error.stack : null });
  }
}
