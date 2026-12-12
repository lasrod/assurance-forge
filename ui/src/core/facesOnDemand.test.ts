import { describe, expect, it, vi } from 'vitest';
import type { Core } from './Core';
import { FACES_WANTED, facesOnDemand, wantsFaces } from './facesOnDemand';

/** A core whose layouts want the Japanese faces until `faces` has handed them in, as af-wasm's do (#1124). */
function stub(wanting: boolean) {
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
    outline: vi.fn(async () => null),
  } as unknown as Core;
  const faces = vi.fn(async () => {
    state.faces = true;
  });
  return { core, faces, wrapped: facesOnDemand(core, faces) };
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

  it('knows the core’s word for it', () => {
    expect(wantsFaces(new Error(FACES_WANTED))).toBe(true);
    expect(wantsFaces(new Error('font-missing'))).toBe(false);
    expect(wantsFaces(FACES_WANTED)).toBe(false);
  });
});
