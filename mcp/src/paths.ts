/**
 * Ids and URL paths built from tool arguments.
 *
 * Tool arguments come from a model, and a model can be steered by prompt injection. An id
 * dropped into a path as-is lets `../other-route?x=` walk out of the intended endpoint:
 * fetch resolves `..` segments before sending and `?` / `#` cut off the rest of the path,
 * so a read-only tool could reach any other route the API key allows (CWE-22). Two layers
 * stop that, and both must hold on their own:
 *
 *   1. Every id argument is checked against a strict pattern in the tool's input schema,
 *      so a bad id never reaches a handler (and no request is made).
 *   2. Every path is built by `apiPath`, which percent-encodes each segment and refuses
 *      empty, `.` and `..` segments - `encodeURIComponent` alone leaves `.` and `..` as they
 *      are, and fetch treats them as directory steps.
 *
 * Query strings go through `withQuery` (URLSearchParams), never string concatenation.
 */
import { z } from 'zod';

/** GPUtw instance ids are UUIDs (Prisma `@default(uuid())`; the REST docs write `<uuid>`). */
export const UUID_RE = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;

/** Model API video job ids: `vid_` followed by an opaque token (today 24 hex characters). */
export const VIDEO_ID_RE = /^vid_[A-Za-z0-9]{1,128}$/;

/** Fallback for other opaque ids: letters, digits, `_` and `-` only - never `.`, `/`, `?`, `#` or `%`. */
export const OPAQUE_ID_RE = /^[A-Za-z0-9_-]{1,128}$/;

/** Schema for an instance id argument. */
export function instanceIdSchema() {
  return z
    .string()
    .regex(UUID_RE, 'instanceId must be an instance UUID as returned by list-instances')
    .describe('Instance id (UUID) from list-instances or create-instance');
}

/** Schema for a model API video job id argument. */
export function videoIdSchema() {
  return z
    .string()
    .regex(VIDEO_ID_RE, 'id must be a video job id (vid_…) as returned by create-video')
    .describe('vid_… id from create-video');
}

/** Schema for any other opaque id that ends up in a URL path. */
export function opaqueIdSchema(what = 'id') {
  return z.string().regex(OPAQUE_ID_RE, `${what} may only contain letters, digits, "_" and "-" (1-128 characters)`);
}

/** A path segment that would change which endpoint is called. */
export class UnsafePathSegmentError extends Error {
  constructor(segment: string) {
    super(`Refused to build an API path from the value ${JSON.stringify(segment.slice(0, 80))}. Nothing was sent.`);
    this.name = 'UnsafePathSegmentError';
  }
}

/**
 * Join segments into an absolute API path, percent-encoding each one.
 * `apiPath('instances', id, 'status')` -> `/instances/<id>/status`.
 */
export function apiPath(...segments: (string | number)[]): string {
  if (segments.length === 0) throw new UnsafePathSegmentError('');
  return (
    '/' +
    segments
      .map((seg) => {
        const s = String(seg);
        if (s === '' || s === '.' || s === '..') throw new UnsafePathSegmentError(s);
        return encodeURIComponent(s);
      })
      .join('/')
  );
}

/** Append a query string built with URLSearchParams; undefined values are left out. */
export function withQuery(path: string, params: Record<string, string | number | boolean | undefined>): string {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(params)) {
    if (v !== undefined) q.set(k, String(v));
  }
  const qs = q.toString();
  return qs ? `${path}?${qs}` : path;
}

/**
 * Last line of defence in the HTTP clients: the path part (before `?`) must start with `/`,
 * contain no `#`, and have no empty, `.` or `..` segment - also in their percent-encoded
 * spellings (`%2e`), which the URL parser treats as dots too.
 */
export function assertSafePath(path: string): void {
  const q = path.indexOf('?');
  const p = q === -1 ? path : path.slice(0, q);
  if (!p.startsWith('/') || path.includes('#') || p.includes('\\')) throw new UnsafePathSegmentError(path);
  for (const seg of p.slice(1).split('/')) {
    const dots = seg.replace(/%2e/gi, '.');
    if (seg === '' || dots === '.' || dots === '..') throw new UnsafePathSegmentError(path);
  }
}
