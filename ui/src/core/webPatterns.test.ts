import { describe, expect, it } from 'vitest';
import { fileText, newlyPicked } from './webPatterns';

const bytes = (text: string) => new TextEncoder().encode(text);

describe('newlyPicked', () => {
  it('keeps each file once, skipping one the library holds with the same name and bytes', () => {
    const kept = [{ name: 'a.sacm', bytes: bytes('one') }];
    const picked = [
      { name: 'a.sacm', bytes: bytes('one') },
      { name: 'a.sacm', bytes: bytes('two') },
      { name: 'b.sacm', bytes: bytes('one') },
      { name: 'b.sacm', bytes: bytes('one') },
    ];
    // The same name with other bytes is kept beside it: nothing is dropped but by the user.
    expect(newlyPicked(kept, picked).map((file) => `${file.name}:${new TextDecoder().decode(file.bytes)}`)).toEqual(['a.sacm:two', 'b.sacm:one']);
  });
});

describe('fileText', () => {
  it('reads UTF-8, and nothing of a file that is not', () => {
    expect(fileText(bytes('パターン'))).toBe('パターン');
    expect(fileText(new Uint8Array([0x3c, 0xff, 0xfe]))).toBe('');
  });
});
