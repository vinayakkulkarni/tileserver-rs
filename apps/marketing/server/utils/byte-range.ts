import type { ByteRange } from '../types/byte-range';

const SINGLE_RANGE = /^bytes=(\d*)-(\d*)$/;

/**
 * Resolves a `Range` request header for a file of `size` bytes (RFC 9110).
 * A header that is absent, malformed or asks for more than one range gives
 * the full file, as the RFC permits.
 */
export function resolveByteRange(
  header: string | undefined,
  size: number,
): ByteRange {
  const match = header ? SINGLE_RANGE.exec(header.trim()) : null;
  if (!match || size === 0) return { kind: 'full' };

  const [, first = '', last = ''] = match;
  if (first === '' && last === '') return { kind: 'full' };

  // `bytes=-N`: the last N bytes.
  if (first === '') {
    const suffix = Number(last);
    if (suffix === 0) return { kind: 'unsatisfiable' };
    return {
      kind: 'partial',
      start: Math.max(0, size - suffix),
      end: size - 1,
    };
  }

  const start = Number(first);
  const end = last === '' ? size - 1 : Math.min(Number(last), size - 1);
  if (start >= size) return { kind: 'unsatisfiable' };
  if (start > end) return { kind: 'full' };
  return { kind: 'partial', start, end };
}
