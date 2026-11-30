/**
 * Model API (主權模型 API): MiniMax H3 video, Breeze ASR 25 speech-to-text, BreezyVoice
 * text-to-speech, and the model list. Registered only when GPUTW_MODEL_KEY is set, because
 * the model API uses its own key (gtv_live_… / gtv_test_…), not the REST API key. Every
 * call except list-models / get-video bills the GPUtw balance.
 */
import { readFile, stat, writeFile } from 'node:fs/promises';
import { basename } from 'node:path';
import { z } from 'zod';
import type { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import type { ModelClient } from '../modelClient.js';
import { IDEMPOTENT_WRITE, READ_ONLY, WRITE, guard, ok, type ToolRuntime } from './runtime.js';

const RESOLUTIONS = ['480p', '720p', '768p', '1080p', '2k'] as const;
/** Published per-resolution length caps; everything else allows 1-15 s. */
const MAX_SECONDS: Record<string, number> = { '768p': 12, '2k': 10 };

const VIDEO_KEYS = [
  'id', 'status', 'progress', 'model', 'seconds', 'size', 'created_at', 'completed_at', 'expires_at',
  'queue_position', 'estimated_wait_seconds', 'error',
] as const;

function projectVideo(v: unknown): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  if (!v || typeof v !== 'object') return out;
  for (const k of VIDEO_KEYS) {
    const val = (v as Record<string, unknown>)[k];
    if (val !== undefined) out[k] = val;
  }
  return out;
}

function safeId(id: string): string {
  return encodeURIComponent(id);
}

export function registerModelTools(server: McpServer, _rt: ToolRuntime, models: ModelClient): void {
  server.registerTool(
    'list-models',
    {
      title: 'List model API models',
      description:
        'Models available on the GPUtw model API (OpenAI-compatible, https://models.gputw.ai/v1): chat ' +
        '(gemma-4-26b-a4b, medgemma-1.5-4b), speech-to-text (breeze-asr-25), text-to-speech (breezyvoice) ' +
        'and video (minimax-h3). Chat is best called directly with any OpenAI SDK using the same key; ' +
        'these tools cover video and speech. Prices are on the dashboard model page.',
      annotations: READ_ONLY,
    },
    async () =>
      guard(async () => {
        const d = await models.json<{ data?: { id?: string }[] }>('/models');
        const ids = (d.data ?? []).map((m) => m.id).filter(Boolean);
        return ok(ids, `${ids.length} model(s).`);
      })
  );

  server.registerTool(
    'create-video',
    {
      title: 'Generate a video (MiniMax H3)',
      description:
        'Submit an asynchronous MiniMax H3 video job (text or image to video, with sound). BILLED per second ' +
        'of video at the chosen resolution; failed and cancelled jobs are not billed. resolution 480p / 720p / ' +
        '768p (max 12 s) / 1080p / 2k (max 10 s); seconds 1-15. Returns a vid_… id: poll get-video every ' +
        '5-10 s until status is completed or failed, then download-video (kept 24 hours). image_url is the ' +
        'first frame (https:// or data: URL); reference_images with reference_roles (character / scene / ' +
        'prop) and up to 3 reference_audios (only with reference_images) are optional. Confirm cost with ' +
        'the user for long or high-resolution jobs.',
      inputSchema: {
        prompt: z.string().min(1).max(8000),
        resolution: z.enum(RESOLUTIONS).optional().describe('Default 768p'),
        seconds: z.number().int().min(1).max(15).optional().describe('Default 5'),
        aspect_ratio: z.enum(['16:9', '9:16', '1:1', '4:3', '3:4']).optional(),
        image_url: z.string().optional().describe('First frame, https:// or data: URL'),
        last_frame: z.string().optional().describe('Last frame, https:// or data: URL'),
        reference_images: z.array(z.string()).optional(),
        reference_roles: z.array(z.enum(['character', 'scene', 'prop'])).optional(),
        reference_audios: z.array(z.string()).min(1).max(3).optional(),
        generate_audio: z.boolean().optional().describe('Default true'),
        callback_url: z.string().optional().describe('https:// URL notified when the job ends'),
      },
      annotations: WRITE,
    },
    async (args) =>
      guard(async () => {
        const resolution = args.resolution ?? '768p';
        const seconds = args.seconds ?? 5;
        const cap = MAX_SECONDS[resolution];
        if (cap !== undefined && seconds > cap) {
          return ok({}, `${resolution} allows at most ${cap} seconds. Nothing was submitted.`);
        }
        if (args.reference_audios && !args.reference_images) {
          return ok({}, 'reference_audios only works together with reference_images. Nothing was submitted.');
        }
        const v = await models.json('/videos/generations', {
          json: { model: 'minimax-h3', ...args, resolution, seconds },
        });
        const p = projectVideo(v);
        return ok(p, `Submitted ${String(p['id'])}. Poll get-video every 5-10 s until completed or failed.`);
      })
  );

  server.registerTool(
    'get-video',
    {
      title: 'Get a video job',
      description:
        'Status of a video job: queued (with queue_position / estimated_wait_seconds), in_progress (progress ' +
        'is an estimate), completed (download within 24 hours, see expires_at) or failed (error.code; ' +
        'not billed; a cancelled job is failed with code cancelled).',
      inputSchema: { id: z.string().describe('vid_… id from create-video') },
      annotations: READ_ONLY,
    },
    async ({ id }) => guard(async () => ok(projectVideo(await models.json(`/videos/${safeId(id)}`))))
  );

  server.registerTool(
    'download-video',
    {
      title: 'Download a finished video',
      description:
        'Save a completed video as MP4 (what=content, default) or its last frame as PNG (what=last_frame, ' +
        'usable as the next clip\'s image_url) to a local path. Results are kept for 24 hours after completion.',
      inputSchema: {
        id: z.string(),
        localPath: z.string().describe('Absolute path to write, e.g. /tmp/out.mp4'),
        what: z.enum(['content', 'last_frame']).optional(),
      },
      annotations: IDEMPOTENT_WRITE,
    },
    async ({ id, localPath, what }) =>
      guard(async () => {
        const res = await models.raw(`/videos/${safeId(id)}/${what ?? 'content'}`, { timeoutMs: 600_000 });
        const buf = new Uint8Array(await res.arrayBuffer());
        await writeFile(localPath, buf);
        return ok({ localPath, bytes: buf.byteLength }, `Saved ${buf.byteLength} bytes to ${localPath}.`);
      })
  );

  server.registerTool(
    'cancel-video',
    {
      title: 'Cancel a queued video job',
      description: 'Cancel a video job that is still queued. A cancelled job is not billed.',
      inputSchema: { id: z.string() },
      annotations: IDEMPOTENT_WRITE,
    },
    async ({ id }) =>
      guard(async () => ok(projectVideo(await models.json(`/videos/${safeId(id)}/cancel`, { method: 'POST' }))))
  );

  server.registerTool(
    'transcribe-audio',
    {
      title: 'Transcribe audio (Breeze ASR 25)',
      description:
        'Speech to text with Breeze ASR 25, tuned for Taiwanese Mandarin and Mandarin-English code-switching ' +
        '(English terms stay English). BILLED per second of audio (rounded up, at least 1 s; failures not ' +
        'billed). Local file up to 25 MB and 30 minutes (mp3, m4a, wav, webm, ogg, flac, mp4 …). ' +
        'response_format json (default) / text / verbose_json (segments with times) / srt / vtt; set ' +
        'outputPath to save subtitles to a file instead of returning them.',
      inputSchema: {
        localPath: z.string().describe('Absolute path to the audio file'),
        language: z.string().optional().describe('Default zh'),
        prompt: z.string().optional().describe('Vocabulary hint: product names, people, terms'),
        response_format: z.enum(['json', 'text', 'verbose_json', 'srt', 'vtt']).optional(),
        outputPath: z.string().optional().describe('Write the result here instead of returning it'),
      },
      annotations: WRITE,
    },
    async ({ localPath, language, prompt, response_format, outputPath }) =>
      guard(async () => {
        const info = await stat(localPath).catch(() => null);
        if (!info?.isFile()) return ok({}, `Not a readable file: ${localPath}. Nothing was sent.`);
        if (info.size > 25 * 1024 * 1024) return ok({}, 'The file is larger than 25 MB. Nothing was sent.');
        const form = new FormData();
        form.set('file', new Blob([await readFile(localPath)]), basename(localPath));
        form.set('model', 'breeze-asr-25');
        if (language) form.set('language', language);
        if (prompt) form.set('prompt', prompt);
        if (response_format) form.set('response_format', response_format);
        const res = await models.raw('/audio/transcriptions', { method: 'POST', form, timeoutMs: 600_000 });
        const text = await res.text();
        if (outputPath) {
          await writeFile(outputPath, text, 'utf8');
          return ok({ outputPath, chars: text.length }, `Saved the transcript to ${outputPath}.`);
        }
        return ok(text);
      })
  );

  server.registerTool(
    'synthesize-speech',
    {
      title: 'Text to speech (BreezyVoice)',
      description:
        'Read text aloud in Taiwanese Mandarin with BreezyVoice and save the audio locally. Numbers, dates ' +
        'and amounts are read the Taiwanese way. BILLED per input character (per 1,000 characters price; at ' +
        'least 1; failures not billed). Up to 2,000 characters. Preset voices only (tw-female-1); cloning a ' +
        'voice from a recording is not offered.',
      inputSchema: {
        input: z.string().min(1).max(2000),
        outputPath: z.string().describe('Absolute path to write, e.g. /tmp/hello.mp3'),
        voice: z.string().optional().describe('Default tw-female-1'),
        response_format: z.enum(['mp3', 'wav', 'opus', 'pcm']).optional(),
        speed: z.number().min(0.25).max(4).optional(),
      },
      annotations: WRITE,
    },
    async ({ input, outputPath, voice, response_format, speed }) =>
      guard(async () => {
        const res = await models.raw('/audio/speech', {
          json: { model: 'breezyvoice', voice: voice ?? 'tw-female-1', input, response_format, speed },
          timeoutMs: 300_000,
        });
        const buf = new Uint8Array(await res.arrayBuffer());
        await writeFile(outputPath, buf);
        return ok({ outputPath, bytes: buf.byteLength }, `Saved ${buf.byteLength} bytes of audio to ${outputPath}.`);
      })
  );
}
