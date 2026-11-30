/** Overseas data centers (GPUtw 海外機房): offers and quotes. Creating one is create-instance. */
import { z } from 'zod';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { READ_ONLY, guard, ok, type ToolRuntime } from './runtime.js';

type Rec = Record<string, unknown>;

function projectOffer(o: Rec): Rec {
  const regions = Array.isArray(o['regions']) ? (o['regions'] as Rec[]) : [];
  return {
    catalogId: o['catalogId'],
    name: o['name'],
    vramGb: o['vramGb'],
    architecture: o['architecture'],
    maxCount: o['maxCount'],
    gpuNtdHr: o['gpuNtdHr'],
    regions: regions.map((r) => ({ region: r['region'], availability: r['availability'] })),
  };
}

export function registerOverseasTools(server: McpServer, rt: ToolRuntime): void {
  server.registerTool(
    'list-overseas-gpus',
    {
      title: 'List overseas GPU offers',
      description:
        'GPUs in GPUtw overseas data centers (Europe, the Americas, Asia excluding China, Oceania), rented ' +
        'with the same account, API key and NT$ billing as Taiwan machines. Each offer has catalogId, ' +
        'gpuNtdHr (NT$ per GPU per hour), maxCount and regions[] with availability (HIGH / MEDIUM / LOW / ' +
        'NONE); templates[] lists the startable template ids. Then get-overseas-quote, then create-instance ' +
        'with catalogId + region instead of nodeId. Differences from Taiwan: billing starts when the machine ' +
        'is allocated (not at RUNNING), stop DELETES /workspace, no custom bandwidth or /dev/shm, TCP only ' +
        '(no UDP), and paid balance is required (trial credit does not apply).',
      inputSchema: {
        minVramGb: z.number().int().optional().describe('Only offers with at least this much VRAM'),
        availableOnly: z.boolean().optional().describe('Hide offers with no stock in any region'),
      },
      annotations: READ_ONLY,
    },
    async ({ minVramGb, availableOnly }) =>
      guard(async () => {
        const d = await rt.client.request<Rec>('/gpus/foreign', { auth: false });
        if (d['enabled'] === false) return ok({}, 'Overseas data centers are not available right now.');
        let offers = (Array.isArray(d['offers']) ? (d['offers'] as Rec[]) : []).map(projectOffer);
        if (minVramGb !== undefined) offers = offers.filter((o) => Number(o['vramGb']) >= minVramGb);
        if (availableOnly) {
          offers = offers.filter((o) =>
            (o['regions'] as Rec[]).some((r) => r['availability'] && r['availability'] !== 'NONE')
          );
        }
        const templates = Array.isArray(d['templates'])
          ? (d['templates'] as Rec[]).map((t) => ({ id: t['id'], label: t['label'], minVramGb: t['minVramGb'], firstStartMin: t['firstStartMin'] }))
          : [];
        return ok({ offers, templates }, `${offers.length} overseas offer(s).`);
      })
  );

  server.registerTool(
    'get-overseas-quote',
    {
      title: 'Quote an overseas instance',
      description:
        'Exact NT$/hour for an overseas offer before creating it: gpuNtdHr, volumeNtdHr, ' +
        'containerDiskNtdHr and runningNtdHr (the total while running). volumeGb is the /workspace size ' +
        '(10-4096, default 50). Starting needs paid balance for at least two hours at this rate.',
      inputSchema: {
        catalogId: z.string().describe('catalogId from list-overseas-gpus'),
        gpuCount: z.number().int().min(1).max(8).optional(),
        volumeGb: z.number().int().min(10).max(4096).optional(),
      },
      annotations: READ_ONLY,
    },
    async ({ catalogId, gpuCount, volumeGb }) =>
      guard(async () => {
        const q = new URLSearchParams({
          catalogId,
          gpuCount: String(gpuCount ?? 1),
          volumeGb: String(volumeGb ?? 50),
        });
        const d = await rt.client.request<Rec>(`/gpus/foreign/quote?${q.toString()}`, { auth: false });
        const pick: Rec = {};
        for (const k of ['gpuNtdHr', 'volumeNtdHr', 'containerDiskNtdHr', 'runningNtdHr']) {
          if (d[k] !== undefined) pick[k] = d[k];
        }
        return ok(pick, `About NT$${String(d['runningNtdHr'])}/hour while running.`);
      })
  );
}
