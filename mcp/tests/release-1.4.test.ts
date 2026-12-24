import { describe, expect, it } from 'vitest';
import { connect, isError, stubFetch, textOf } from './helpers.js';

/** A well-formed instance id: tools refuse anything that is not a UUID. */
const IID = '3f2b8c1e-9d4a-4e6b-8a7c-1b2d3e4f5a6b';

describe('vault sync gate (428 VAULT_SYNC_PENDING)', () => {
  it('turns the documented code into a wait-or-acknowledge hint', async () => {
    const { fetchImpl } = stubFetch([
      {
        match: '/instances/create',
        status: 428,
        raw: JSON.stringify({
          success: false, data: null, error: 'Your latest files are still syncing',
          code: 'VAULT_SYNC_PENDING', details: { etaMinutes: 4 },
        }),
      },
    ]);
    const { client } = await connect({ fetchImpl });
    const r = await client.callTool({ name: 'create-instance', arguments: { nodeId: 'n1', templateId: 't1' } });
    expect(isError(r)).toBe(true);
    expect(textOf(r)).toContain('vaultSyncAck=true');
    expect(textOf(r)).toContain('about 4 min');
  });

  it('passes vaultSyncAck through on create', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: '/instances/create', data: { id: 'i1', hourlyRate: 1 } }]);
    const { client } = await connect({ fetchImpl });
    await client.callTool({ name: 'create-instance', arguments: { nodeId: 'n1', templateId: 't1', vaultSyncAck: true } });
    expect(JSON.parse(calls[0]!.body!)).toMatchObject({ vaultSyncAck: true });
  });
});

describe('overseas', () => {
  it('requires catalogId + region instead of nodeId', async () => {
    const { fetchImpl, calls } = stubFetch([]);
    const { client } = await connect({ fetchImpl });
    const r = await client.callTool({ name: 'create-instance', arguments: { catalogId: 'c1', template: 'pytorch' } });
    expect(textOf(r)).toContain('Nothing was deployed');
    expect(calls).toHaveLength(0);
  });

  it('creates with catalogId + region and says billing started at allocation', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: '/instances/create', data: { id: 'i9', hourlyRate: 2 } }]);
    const { client } = await connect({ fetchImpl });
    const r = await client.callTool({
      name: 'create-instance',
      arguments: { catalogId: 'c1', region: 'EUROPE', gpuCount: 1, volumeGb: 50, template: 'pytorch' },
    });
    expect(JSON.parse(calls[0]!.body!)).toMatchObject({ catalogId: 'c1', region: 'EUROPE' });
    expect(textOf(r)).toContain('Overseas');
  });

  it('projects offers to region availability, unauthenticated', async () => {
    const { fetchImpl, calls } = stubFetch([
      {
        match: '/gpus/foreign',
        data: {
          enabled: true,
          offers: [
            { catalogId: 'c1', name: 'H100', vramGb: 80, maxCount: 8, gpuNtdHr: 150,
              regions: [{ region: 'EUROPE', availability: 'HIGH', label: { en: 'x' } }], community: [{ country: 'XX' }] },
            { catalogId: 'c2', name: 'T4', vramGb: 16, maxCount: 1, gpuNtdHr: 10,
              regions: [{ region: 'ASIA', availability: 'NONE' }] },
          ],
          templates: [{ id: 'pytorch', label: 'PyTorch', minVramGb: null, firstStartMin: 4 }],
        },
      },
    ]);
    const { client } = await connect({ fetchImpl });
    const text = textOf(await client.callTool({ name: 'list-overseas-gpus', arguments: { availableOnly: true } }));
    expect(text).toContain('1 overseas offer');
    expect(text).not.toContain('community');
    expect(calls[0]!.headers['Authorization']).toBeUndefined();
  });
});

describe('restart-container', () => {
  it('keeps /workspace unless told otherwise', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: '/pod/restart', data: { ok: true } }]);
    const { client } = await connect({ fetchImpl });
    const r = await client.callTool({ name: 'restart-container', arguments: { instanceId: IID } });
    expect(JSON.parse(calls[0]!.body!)).toEqual({});
    expect(textOf(r)).toContain('kept');
    await client.callTool({ name: 'restart-container', arguments: { instanceId: IID, keepWorkspace: false } });
    expect(JSON.parse(calls[1]!.body!)).toEqual({ keepWorkspace: false });
  });
});

describe('switch-instance-image', () => {
  it('needs exactly one image source and uses PUT', async () => {
    const { fetchImpl, calls } = stubFetch([{ match: `/instances/${IID}`, method: 'PUT', data: { id: 'i1', status: 'DEPLOYING' } }]);
    const { client } = await connect({ fetchImpl });
    const bad = await client.callTool({ name: 'switch-instance-image', arguments: { instanceId: IID } });
    expect(textOf(bad)).toContain('Nothing was changed');
    await client.callTool({
      name: 'switch-instance-image',
      arguments: { instanceId: IID, customImage: { dockerImage: 'ghcr.io/acme/app:1.0', sshEnabled: true } },
    });
    expect(calls).toHaveLength(1);
    expect(calls[0]!.method).toBe('PUT');
  });
});

describe('model API tools', () => {
  function modelFetch(status: number, body: unknown) {
    const calls: { url: string; headers: Record<string, string>; body?: string }[] = [];
    const fetchImpl = (async (input: string | URL | Request, init?: RequestInit) => {
      calls.push({ url: String(input), headers: (init?.headers ?? {}) as Record<string, string>,
        body: typeof init?.body === 'string' ? init.body : undefined });
      return new Response(JSON.stringify(body), { status });
    }) as unknown as typeof globalThis.fetch;
    return { fetchImpl, calls };
  }

  it('uses the model key and base, never the REST key', async () => {
    const { fetchImpl, calls } = modelFetch(200, { id: 'vid_1', object: 'video', status: 'queued', queue_position: 2 });
    const { client } = await connect({ fetchImpl, modelKey: 'gtv_live_abc123' });
    const r = await client.callTool({ name: 'create-video', arguments: { prompt: 'a bird', resolution: '720p', seconds: 5 } });
    expect(calls[0]!.url).toBe('https://models.gputw.ai/v1/videos/generations');
    expect(calls[0]!.headers['Authorization']).toBe('Bearer gtv_live_abc123');
    expect(JSON.parse(calls[0]!.body!)).toMatchObject({ model: 'minimax-h3', resolution: '720p' });
    expect(textOf(r)).toContain('vid_1');
  });

  it('enforces the published length caps before submitting', async () => {
    const { fetchImpl, calls } = modelFetch(200, {});
    const { client } = await connect({ fetchImpl, modelKey: 'gtv_live_abc123' });
    const r = await client.callTool({ name: 'create-video', arguments: { prompt: 'x', resolution: '2k', seconds: 15 } });
    expect(textOf(r)).toContain('at most 10 seconds');
    expect(calls).toHaveLength(0);
  });

  it('translates model API error codes and redacts model keys', async () => {
    const { fetchImpl } = modelFetch(402, { error: { code: 'insufficient_balance', message: 'top up gtv_live_abc123' } });
    const { client } = await connect({ fetchImpl, modelKey: 'gtv_live_abc123' });
    const r = await client.callTool({ name: 'get-video', arguments: { id: 'vid_1' } });
    expect(isError(r)).toBe(true);
    expect(textOf(r)).toContain('top up');
    expect(textOf(r)).not.toContain('gtv_live_abc123');
  });
});
