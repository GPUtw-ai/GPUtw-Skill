/**
 * Client for the GPUtw model API (主權模型 API, https://models.gputw.ai/v1).
 *
 * It is a different service from the REST API: OpenAI-compatible paths, its own key
 * (`gtv_live_…` / `gtv_test_…`, created on the dashboard's model page) and OpenAI-style
 * errors `{ "error": { "code", "message", "retry_after"? } }` instead of the GPUtw envelope.
 * The same invariants hold as in client.ts: a User-Agent is always sent, the key only
 * travels in the Authorization header, and it never appears in anything handed back.
 */
import { redactKeys } from './errors.js';
import type { FetchLike } from './client.js';
import { assertSafePath } from './paths.js';

export const DEFAULT_MODEL_BASE = 'https://models.gputw.ai/v1';

export interface ModelClientOptions {
  apiKey: string;
  base?: string;
  userAgent: string;
  fetchImpl?: FetchLike;
}

export class ModelApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string | undefined,
    readonly detail: string,
    readonly retryAfter?: number
  ) {
    super(redactKeys(detail));
    this.name = 'ModelApiError';
  }

  toAgentMessage(): string {
    const head = `GPUtw model API error ${this.status}${this.code ? ` ${this.code}` : ''}: ${redactKeys(this.detail).slice(0, 400)}`;
    const hint = this.hint();
    return hint ? `${head}\n\nWhat to do: ${hint}` : head;
  }

  private hint(): string | undefined {
    const wait = this.retryAfter !== undefined ? ` Wait ${this.retryAfter} s before retrying.` : '';
    switch (this.code) {
      case 'invalid_api_key':
        return 'GPUTW_MODEL_KEY is missing, revoked or unknown. Create a model key (gtv_live_…) on the dashboard: API & Models → Sovereign Models. It is not the same key as GPUTW_API_KEY.';
      case 'key_expired':
        return 'the model key passed its expiry date. Extend it or create a new one on the dashboard.';
      case 'insufficient_balance':
        return 'the GPUtw balance is used up. The user must top up in the dashboard; do not retry.';
      case 'model_not_allowed':
        return 'this key is limited to other models. Change its allowed models on the keys page, or use a different key.';
      case 'key_budget_exceeded':
        return "the key reached its monthly or total spending limit. Raise the limit on the keys page or wait for next month (Asia/Taipei).";
      case 'concurrency_limit':
      case 'rate_limited':
      case 'capacity_exceeded':
        return `the account limit for this model was reached.${wait} Lower the number of parallel requests.`;
      case 'model_not_available':
        return `the model is starting or at capacity.${wait}`;
      case 'audio_too_long':
        return 'the audio is longer than 30 minutes (60 seconds on a test key). Split it first.';
      case 'file_too_large':
        return 'the upload is larger than 25 MB. Compress or split the audio first.';
      case 'input_too_long':
        return 'the text is longer than 2,000 characters (200 on a test key). Split it into several requests.';
      default:
        if (this.status === 0) return 'network error - check connectivity and GPUTW_MODEL_BASE.';
        if (this.status >= 500) return `server-side error.${wait || ' Retry with backoff.'}`;
        return undefined;
    }
  }
}

interface Req {
  method?: string;
  json?: unknown;
  form?: FormData;
  timeoutMs?: number;
}

export class ModelClient {
  readonly base: string;
  private readonly apiKey: string;
  private readonly userAgent: string;
  private readonly fetchImpl: FetchLike;

  constructor(opts: ModelClientOptions) {
    this.apiKey = opts.apiKey;
    this.base = (opts.base ?? DEFAULT_MODEL_BASE).replace(/\/+$/, '');
    this.userAgent = opts.userAgent;
    this.fetchImpl = opts.fetchImpl ?? globalThis.fetch;
  }

  /** Raw response for a successful call; throws ModelApiError otherwise. */
  async raw(path: string, req: Req = {}): Promise<Response> {
    // Never let a path walk out of the endpoint it was built for (see paths.ts).
    assertSafePath(path);
    const headers: Record<string, string> = {
      'User-Agent': this.userAgent,
      Authorization: `Bearer ${this.apiKey}`,
    };
    let body: BodyInit | undefined;
    if (req.json !== undefined) {
      body = JSON.stringify(req.json);
      headers['Content-Type'] = 'application/json';
    } else if (req.form) {
      body = req.form;
    }
    const ac = new AbortController();
    const timer = setTimeout(() => ac.abort(), req.timeoutMs ?? 120_000);
    let res: Response;
    try {
      res = await this.fetchImpl(`${this.base}${path}`, {
        method: req.method ?? (body ? 'POST' : 'GET'),
        headers,
        body,
        signal: ac.signal,
      });
    } catch (err) {
      throw new ModelApiError(0, undefined, err instanceof Error ? err.message : String(err));
    } finally {
      clearTimeout(timer);
    }
    if (!res.ok) {
      const text = await res.text().catch(() => '');
      let code: string | undefined;
      let message = text;
      let retryAfter: number | undefined;
      try {
        const e = (JSON.parse(text) as { error?: { code?: string; message?: string; retry_after?: number } }).error;
        if (e) {
          code = e.code;
          message = e.message ?? text;
          retryAfter = typeof e.retry_after === 'number' ? e.retry_after : undefined;
        }
      } catch {
        /* not JSON - keep the raw text */
      }
      throw new ModelApiError(res.status, code, message, retryAfter);
    }
    return res;
  }

  async json<T = unknown>(path: string, req: Req = {}): Promise<T> {
    const res = await this.raw(path, req);
    return (await res.json()) as T;
  }
}
