import { defineHandler, sendRedirect } from 'nuxt/server';
import type { AssetFetcher } from '../types/byte-range';
import { resolveByteRange } from '../utils/byte-range';

// Cloudflare Workers static assets ignore the `Range` header: they answer
// 200 with the whole file, and Safari does not play a video without byte
// ranges. So the files are in public/_videos/, and this middleware serves
// them at /videos/<name> with 206 support. (A file that is in public/videos/
// never reaches this code: Cloudflare and Nitro serve it first.)
// https://developers.cloudflare.com/workers/static-assets/billing-and-limitations/#range-requests
const VIDEO_PATH = /^\/videos\/([\w.-]+)$/;

export default defineHandler(async (event) => {
  const name = VIDEO_PATH.exec(event.url.pathname)?.[1];
  if (!name) return;
  const { method, headers: requestHeaders, runtime } = event.req;
  if (method !== 'GET' && method !== 'HEAD') return;

  // `nuxt dev` has no assets binding. Its static server supports ranges.
  const assets: AssetFetcher | undefined = runtime?.cloudflare?.env?.ASSETS;
  if (!assets) return sendRedirect(event, `/_videos/${name}`);

  const conditional = new Headers();
  for (const header of ['if-none-match', 'if-modified-since']) {
    const value = requestHeaders.get(header);
    if (value) conditional.set(header, value);
  }
  const asset = await assets.fetch(
    new Request(new URL(`/_videos/${name}`, event.url), {
      headers: conditional,
    }),
  );
  // Any status other than 200 and 304 (a 404) falls through to Nuxt.
  if (asset.status !== 200 && asset.status !== 304) return;

  const headers = new Headers(asset.headers);
  headers.set('accept-ranges', 'bytes');
  // The /videos/** route rule in nuxt.config.ts sets the cache header.
  headers.delete('cache-control');
  if (asset.status === 304) return new Response(null, { status: 304, headers });
  const noBody = method === 'HEAD';

  const rangeHeader = requestHeaders.get('range');
  // A stale If-Range validator means the client has parts of an old file.
  const ifRange = requestHeaders.get('if-range');
  const stale = ifRange !== null && ifRange !== asset.headers.get('etag');
  if (!rangeHeader || stale) {
    return new Response(noBody ? null : asset.body, { status: 200, headers });
  }

  const file = await asset.arrayBuffer();
  const range = resolveByteRange(rangeHeader, file.byteLength);
  if (range.kind === 'full') {
    return new Response(noBody ? null : file, { status: 200, headers });
  }
  if (range.kind === 'unsatisfiable') {
    headers.set('content-range', `bytes */${file.byteLength}`);
    headers.delete('content-length');
    return new Response(null, { status: 416, headers });
  }

  headers.set(
    'content-range',
    `bytes ${range.start}-${range.end}/${file.byteLength}`,
  );
  headers.set('content-length', String(range.end - range.start + 1));
  return new Response(noBody ? null : file.slice(range.start, range.end + 1), {
    status: 206,
    headers,
  });
});
