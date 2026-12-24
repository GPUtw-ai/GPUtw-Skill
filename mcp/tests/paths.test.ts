import { describe, expect, it } from 'vitest';
import { GputwClient } from '../src/client.js';
import { ModelClient } from '../src/modelClient.js';
import {
  OPAQUE_ID_RE,
  UUID_RE,
  VIDEO_ID_RE,
  UnsafePathSegmentError,
  apiPath,
  assertSafePath,
  instanceIdSchema,
  videoIdSchema,
  withQuery,
} from '../src/paths.js';
import { connect, isError, stubFetch } from './helpers.js';

const IID = '3f2b8c1e-9d4a-4e6b-8a7c-1b2d3e4f5a6b';
const VID = 'vid_0123456789abcdef01234567';

// Values a prompt-injected model could send to walk out of the intended endpoint.
const HOSTILE = [
  '../x?',
  '../other-route?x=',
  '..',
  '.',
  'a/b',
  'a#b',
  'a?b',
  '%2e%2e/x',
  '%2e%2e',
  '..%2f..%2fapi-keys',
  'a\\b',
  '',
  ' ',
  `${IID}/../../api-keys`,
  `${IID}?`,
  `${IID}#`,
  `${IID}\n`,
  'x'.repeat(10_000),
  '0'.repeat(129),
];

describe('id schemas', () => {
  it.each(HOSTILE)('instanceId rejects %j', (v) => {
    expect(instanceIdSchema().safeParse(v).success).toBe(false);
    expect(UUID_RE.test(v)).toBe(false);
  });

  it.each(HOSTILE)('video id rejects %j', (v) => {
    expect(videoIdSchema().safeParse(v).success).toBe(false);
    expect(VIDEO_ID_RE.test(v)).toBe(false);
  });

  it.each(HOSTILE)('opaque id rejects %j', (v) => {
    expect(OPAQUE_ID_RE.test(v)).toBe(false);
  });

  it('accepts well-formed ids', () => {
    expect(instanceIdSchema().safeParse(IID).success).toBe(true);
    expect(instanceIdSchema().safeParse(IID.toUpperCase()).success).toBe(true);
    expect(videoIdSchema().safeParse(VID).success).toBe(true);
    expect(OPAQUE_ID_RE.test('pytorch_2-4')).toBe(true);
  });
});

describe('apiPath', () => {
  it('builds and encodes segments', () => {
    expect(apiPath('instances', IID, 'status')).toBe(`/instances/${IID}/status`);
    expect(apiPath('vault', 'uploads', 'u1', 'parts', 3)).toBe('/vault/uploads/u1/parts/3');
    expect(apiPath('x', 'a/b')).toBe('/x/a%2Fb');
    expect(apiPath('x', 'a?b')).toBe('/x/a%3Fb');
    expect(apiPath('x', 'a#b')).toBe('/x/a%23b');
    expect(apiPath('x', '%2e%2e')).toBe('/x/%252e%252e');
    expect(apiPath('x', '../x?')).toBe('/x/..%2Fx%3F');
  });

  it.each(['', '.', '..'])('refuses the segment %j', (seg) => {
    expect(() => apiPath('instances', seg, 'status')).toThrow(UnsafePathSegmentError);
  });

  it('keeps every hostile value inside its own segment once resolved by the URL parser', () => {
    for (const v of HOSTILE) {
      let p: string;
      try {
        p = apiPath('instances', v, 'status');
      } catch (e) {
        expect(e).toBeInstanceOf(UnsafePathSegmentError);
        continue;
      }
      const u = new URL(`https://api.example/api${p}`);
      expect(u.pathname.startsWith('/api/instances/')).toBe(true);
      expect(u.pathname.endsWith('/status')).toBe(true);
      expect(u.pathname.split('/')).toHaveLength(5);
      expect(u.search).toBe('');
      expect(u.hash).toBe('');
    }
  });
});

describe('withQuery', () => {
  it('encodes values and drops undefined', () => {
    expect(withQuery('/vault/list', { path: 'a b&c=d#e' })).toBe('/vault/list?path=a+b%26c%3Dd%23e');
    expect(withQuery('/x', { a: undefined, b: 2, c: true })).toBe('/x?b=2&c=true');
    expect(withQuery('/x', {})).toBe('/x');
  });
});

describe('assertSafePath', () => {
  it.each(['/instances/../api-keys', '/instances/./x', '/instances/%2e%2e/x', '/instances/.%2E/x', '/a//b', 'instances', '/a#b', '/a\\b'])(
    'refuses %j',
    (p) => expect(() => assertSafePath(p)).toThrow(UnsafePathSegmentError)
  );

  it('allows normal paths and dots inside a query string', () => {
    expect(() => assertSafePath(`/instances/${IID}/status`)).not.toThrow();
    expect(() => assertSafePath('/vault/list?path=../x')).not.toThrow();
  });

  it('is enforced by both HTTP clients before any request', async () => {
    const { fetchImpl, calls } = stubFetch([]);
    const client = new GputwClient({ apiKey: 'gputw_live_testkey0000', userAgent: 't', fetchImpl });
    await expect(client.request('/instances/../api-keys')).rejects.toBeInstanceOf(UnsafePathSegmentError);
    const models = new ModelClient({ apiKey: 'gtv_live_testkey0000', userAgent: 't', fetchImpl });
    await expect(models.raw('/videos/../models')).rejects.toBeInstanceOf(UnsafePathSegmentError);
    expect(calls).toHaveLength(0);
  });
});

/** A tool call either rejected by the MCP layer or answered with isError. */
async function callRejected(
  client: Awaited<ReturnType<typeof connect>>['client'],
  name: string,
  args: Record<string, unknown>
): Promise<boolean> {
  try {
    return isError(await client.callTool({ name, arguments: args }));
  } catch {
    return true;
  }
}

describe('tools never send a request for a bad id', () => {
  const instanceTools: [string, Record<string, unknown>][] = [
    ['get-instance-status', {}],
    ['get-instance-resources', {}],
    ['get-instance-logs', {}],
    ['get-instance-events', {}],
    ['get-instance-metrics', {}],
    ['restart-instance', { mode: 'same' }],
    ['set-instance-auto-stop', { cancel: true }],
    ['rename-instance', { name: 'x' }],
    ['restart-container', {}],
    ['switch-instance-image', { templateId: 't' }],
    ['exec-in-instance', { command: ['ls'] }],
    ['stop-instance', {}],
    ['delete-instance', {}],
  ];

  it.each(instanceTools)('%s', async (name, extra) => {
    const { fetchImpl, calls } = stubFetch([{ match: '/', data: {} }]);
    const { client } = await connect({ fetchImpl, allowExec: true });
    for (const bad of HOSTILE) {
      expect(await callRejected(client, name, { instanceId: bad, ...extra }), `${name} ${JSON.stringify(bad)}`).toBe(true);
    }
    expect(calls).toHaveLength(0);
    // ...while a valid id goes through to the expected endpoint.
    await client.callTool({ name, arguments: { instanceId: IID, ...extra } });
    expect(calls).toHaveLength(1);
    expect(calls[0]!.url.startsWith('https://api.gputw.ai/api/instances/')).toBe(true);
  });

  it('delete-stopped-instances refuses a bad id in the list', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: '/', data: {} }]);
    const { client } = await connect({ fetchImpl });
    expect(await callRejected(client, 'delete-stopped-instances', { instanceIds: [IID, '../x?'] })).toBe(true);
    expect(calls).toHaveLength(0);
  });

  it.each([
    ['get-video', {}],
    ['cancel-video', {}],
    ['download-video', { localPath: '/tmp/never-written.mp4' }],
  ] as [string, Record<string, unknown>][])('%s', async (name, extra) => {
    const { fetchImpl, calls } = stubFetch([]);
    const { client } = await connect({ fetchImpl, modelKey: 'gtv_live_testkey0000' });
    for (const bad of [...HOSTILE, 'vid_../x', 'vid_a/b']) {
      expect(await callRejected(client, name, { id: bad, ...extra }), `${name} ${JSON.stringify(bad)}`).toBe(true);
    }
    expect(calls).toHaveLength(0);
  });

  it('the reported payload never reaches another route', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: '/', data: { secret: 'other route' } }]);
    const { client } = await connect({ fetchImpl });
    const r = await client.callTool({ name: 'get-instance-status', arguments: { instanceId: '../other-route?x=' } }).catch(() => null);
    expect(r === null || isError(r)).toBe(true);
    expect(calls).toHaveLength(0);
  });
});
