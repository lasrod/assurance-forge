import { describe, expect, it, vi } from 'vitest';
import { relayoutFailed, showInstead } from '../document/documentState';
import type { Core, DiagramAt } from './Core';
import { coverageOf, createFacesWait, FACES_WANTED, facesOnDemand, wantsFaces } from './facesOnDemand';
import { StartError } from './start';

/** A core whose layouts want the Japanese faces until `faces` has handed them in, as af-wasm's do (#1124). */
function stub(wanting: boolean, wait?: ReturnType<typeof createFacesWait>) {
  const state = { faces: !wanting };
  const wanted = () => new Error(FACES_WANTED);
  const core = {
    diagram: vi.fn(async () => {
      if (!state.faces) throw wanted();
      return { revision: 1 };
    }),
    patternPreview: vi.fn(async () => (state.faces ? { kind: 'preview' } : { kind: 'refused', code: FACES_WANTED })),
    exportSvg: vi.fn(async () => (state.faces ? { result: 'saved', revision: 0, name: 'case.svg' } : { result: 'refused', code: FACES_WANTED })),
    exportPage: vi.fn(async () => ({ result: 'refused', code: 'AF-EXPORT-001' })),
    setLanguage: vi.fn(async () => undefined),
    readIn: vi.fn(async () => true),
    outline: vi.fn(async () => null),
  } as unknown as Core;
  const faces = vi.fn(async () => {
    state.faces = true;
  });
  return { core, faces, wrapped: facesOnDemand(core, faces, wait) };
}

describe('the Japanese faces on demand (#1124)', () => {
  it('fetches the faces when a diagram wants them, then asks for it again', async () => {
    const { core, faces, wrapped } = stub(true);
    await expect(wrapped.diagram()).resolves.toEqual({ revision: 1 });
    expect(faces).toHaveBeenCalledTimes(1);
    expect(core.diagram).toHaveBeenCalledTimes(2);
  });

  it('fetches nothing for a diagram that does not want them', async () => {
    const { faces, wrapped } = stub(false);
    await expect(wrapped.diagram()).resolves.toEqual({ revision: 1 });
    await wrapped.patternPreview('', {} as never);
    await wrapped.exportSvg({} as never);
    expect(faces).not.toHaveBeenCalled();
  });

  it('answers a preview and an export that want them once they are in', async () => {
    const { faces, wrapped } = stub(true);
    await expect(wrapped.patternPreview('', {} as never)).resolves.toEqual({ kind: 'preview' });
    await expect(wrapped.exportSvg({} as never)).resolves.toMatchObject({ result: 'saved' });
    expect(faces).toHaveBeenCalledTimes(1);
  });

  it('passes on any other refusal or failure as it is', async () => {
    const { core, faces, wrapped } = stub(true);
    await expect(wrapped.exportPage({} as never)).resolves.toEqual({ result: 'refused', code: 'AF-EXPORT-001' });
    vi.mocked(core.diagram).mockRejectedValueOnce(new Error('core-serialize'));
    await expect(wrapped.diagram()).rejects.toThrow('core-serialize');
    expect(faces).not.toHaveBeenCalled();
  });

  it('fails a diagram that wants them when they cannot be fetched', async () => {
    const { core, faces, wrapped } = stub(true);
    faces.mockRejectedValueOnce(new Error('font-missing'));
    await expect(wrapped.diagram()).rejects.toThrow('font-missing');
    expect(core.diagram).toHaveBeenCalledTimes(1);
  });

  it('fetches them as soon as the interface turns to Japanese, and only then', async () => {
    const { core, faces, wrapped } = stub(true);
    await wrapped.setLanguage('en');
    expect(faces).not.toHaveBeenCalled();
    await wrapped.setLanguage('ja');
    expect(faces).toHaveBeenCalledTimes(1);
    expect(core.setLanguage).toHaveBeenLastCalledWith('ja');
  });

  it('fetches them as soon as a case is read in Japanese (#1690)', async () => {
    const { core, faces, wrapped } = stub(true);
    await expect(wrapped.readIn('en')).resolves.toBe(true);
    expect(faces).not.toHaveBeenCalled();
    await expect(wrapped.readIn('ja-JP')).resolves.toBe(true);
    expect(faces).toHaveBeenCalledTimes(1);
    expect(core.readIn).toHaveBeenLastCalledWith('ja-JP');
  });

  it('finishes the switch to Japanese when they cannot be fetched: only a diagram that wants them fails', async () => {
    const { core, faces, wrapped } = stub(true);
    faces.mockRejectedValue(new StartError('font-missing', 'japanese'));
    await expect(wrapped.setLanguage('ja')).resolves.toBeUndefined();
    expect(core.setLanguage).toHaveBeenLastCalledWith('ja');
    await expect(wrapped.diagram()).rejects.toThrow('font-missing');
    // The page, with nothing open, asks the fetch itself to say it failed.
    await expect(wrapped.japaneseFaces?.()).rejects.toThrow('font-missing');
  });

  it('tells while the diagram waits for them, not while the switch to Japanese fetches them', async () => {
    const wait = createFacesWait();
    const heard: boolean[] = [];
    wait.subscribe(() => heard.push(wait.waiting()));
    const { faces, wrapped } = stub(true, wait);
    let release = () => undefined as void;
    faces.mockImplementationOnce(() => new Promise<void>((resolve) => (release = resolve)));
    const switched = wrapped.setLanguage('ja');
    expect(wait.waiting()).toBe(false);
    release();
    await switched;
    expect(heard).toEqual([]);

    const { faces: later, wrapped: other } = stub(true, wait);
    let arrive = () => undefined as void;
    later.mockImplementationOnce(async () => {
      await new Promise<void>((resolve) => (arrive = resolve));
    });
    const drawn = other.diagram();
    await vi.waitFor(() => expect(wait.waiting()).toBe(true));
    arrive();
    await drawn.catch(() => undefined);
    expect(wait.waiting()).toBe(false);
    expect(heard).toEqual([true, false]);
  });

  it('says a layout failed for want of the faces as the fonts’ failure', () => {
    expect(relayoutFailed(new StartError('font-unreadable', 'JapaneseRegular'))).toEqual({ kind: 'fontsFailed', open: true });
    // With nothing open, only the fonts.
    expect(relayoutFailed(new StartError('font-missing', 'japanese'), false)).toEqual({ kind: 'fontsFailed', open: false });
    expect(relayoutFailed(new Error('core-serialize'))).toEqual({ kind: 'relayoutFailed' });
  });

  it('shows another package only once its diagram is laid out, else puts the core back and says why', async () => {
    const at = (pkg: string | null) => ({ revision: 1, layout: 1, package: pkg, architecture: false, diagram: { nodes: [], edges: [] } }) as unknown as DiagramAt;
    const core = {
      showPackage: vi.fn(async () => true),
      showArchitecture: vi.fn(async () => true),
      diagram: vi.fn().mockRejectedValueOnce(new StartError('font-missing', 'japanese')).mockResolvedValueOnce(at('P1')),
    } as unknown as Core;
    const shown = await showInstead(core, (on) => on.showPackage('P2'), at('P1'));
    expect(shown).toEqual({ shown: false, next: at('P1'), failed: { kind: 'fontsFailed', open: true } });
    expect(vi.mocked(core.showPackage).mock.calls).toEqual([['P2'], ['P1']]);

    // Laid out: shown.
    vi.mocked(core.diagram).mockResolvedValueOnce(at('P2'));
    await expect(showInstead(core, (on) => on.showPackage('P2'), at('P1'))).resolves.toEqual({ shown: true, next: at('P2') });
  });

  it('reads the coverage the build tells as the ranges the core takes', () => {
    // 0x41–0x5A, 0x3042, 0x4E00–0x9FFF: gaps and lengths less one.
    expect([...coverageOf([0x41, 0x19, 0x3042 - 0x5a - 1, 0, 0x4e00 - 0x3042 - 1, 0x9fff - 0x4e00])]).toEqual([0x41, 0x5a, 0x3042, 0x3042, 0x4e00, 0x9fff]);
    expect([...coverageOf([])]).toEqual([]);
  });

  it('knows the core’s word for it', () => {
    expect(wantsFaces(new Error(FACES_WANTED))).toBe(true);
    expect(wantsFaces(new Error('font-missing'))).toBe(false);
    expect(wantsFaces(FACES_WANTED)).toBe(false);
  });
});
