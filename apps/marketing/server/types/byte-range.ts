/** What a `Range` request header asks for, for a file of a known size. */
export type ByteRange =
  | { kind: 'full' }
  | { kind: 'partial'; start: number; end: number }
  | { kind: 'unsatisfiable' };

/** The Cloudflare static assets binding (`env.ASSETS`). */
export interface AssetFetcher {
  fetch(request: Request): Promise<Response>;
}
