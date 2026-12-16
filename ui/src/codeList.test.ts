import { describe, expect, it } from 'vitest';
import { codeList, codePieces } from './codeList';

describe('a list of codes drawn a code at a time (#1311)', () => {
  it('gives each code with the comma after it, and reads as the list joined', () => {
    const codes = ['AF-VIEW-004', 'AF-VIEW-019', 'AF-GSN-001'];
    expect(codePieces(codes)).toEqual(['AF-VIEW-004,', 'AF-VIEW-019,', 'AF-GSN-001']);
    expect(codePieces(codes).join(' ')).toBe(codeList(codes));
    expect(codePieces(['AF-VIEW-006'])).toEqual(['AF-VIEW-006']);
    expect(codePieces([])).toEqual([]);
  });
});
