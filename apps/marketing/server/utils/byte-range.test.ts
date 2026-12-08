import { describe, expect, it } from 'vitest';
import { resolveByteRange } from './byte-range';

// Every case is for a file of 1000 bytes (offsets 0 to 999).
const SIZE = 1000;

describe('resolveByteRange', () => {
  it('serves the full file when there is no Range header', () => {
    expect(resolveByteRange(undefined, SIZE)).toEqual({ kind: 'full' });
  });

  it('reads a closed range', () => {
    expect(resolveByteRange('bytes=0-99', SIZE)).toEqual({
      kind: 'partial',
      start: 0,
      end: 99,
    });
  });

  it('reads the two-byte probe that Safari sends first', () => {
    expect(resolveByteRange('bytes=0-1', SIZE)).toEqual({
      kind: 'partial',
      start: 0,
      end: 1,
    });
  });

  it('reads an open range to the last byte', () => {
    expect(resolveByteRange('bytes=500-', SIZE)).toEqual({
      kind: 'partial',
      start: 500,
      end: 999,
    });
  });

  it('reads a suffix range from the end of the file', () => {
    expect(resolveByteRange('bytes=-200', SIZE)).toEqual({
      kind: 'partial',
      start: 800,
      end: 999,
    });
  });

  it('limits a suffix that is longer than the file', () => {
    expect(resolveByteRange('bytes=-5000', SIZE)).toEqual({
      kind: 'partial',
      start: 0,
      end: 999,
    });
  });

  it('limits an end offset that is past the last byte', () => {
    expect(resolveByteRange('bytes=900-5000', SIZE)).toEqual({
      kind: 'partial',
      start: 900,
      end: 999,
    });
  });

  it.each(['bytes=1000-', 'bytes=1000-1100', 'bytes=-0'])(
    'reports %s as unsatisfiable',
    (header) => {
      expect(resolveByteRange(header, SIZE)).toEqual({ kind: 'unsatisfiable' });
    },
  );

  it.each([
    'bytes=5-2',
    'items=0-5',
    'bytes=0-5,10-15',
    'bytes=abc',
    'bytes=-',
    'bytes=1.5-3',
  ])('ignores the header %s and serves the full file', (header) => {
    expect(resolveByteRange(header, SIZE)).toEqual({ kind: 'full' });
  });

  it('serves an empty file in full', () => {
    expect(resolveByteRange('bytes=0-0', 0)).toEqual({ kind: 'full' });
  });
});
