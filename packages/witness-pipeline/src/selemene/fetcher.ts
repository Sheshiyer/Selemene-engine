// ─── Selemene Engine Fetcher ─────────────────────────────────────────
// Ported from witness-agents/scripts/integratedreading/selemene/fetcher.ts
// Adds dependency-injected fetchImpl for testability.

import { SELEMENE_ENGINE_IDS, type SelemeneEngineId, type SelemeneEngineOutput, type BirthData } from './types.js';
export { SELEMENE_ENGINE_IDS, type SelemeneEngineId, type SelemeneEngineOutput, type BirthData } from './types.js';

export const SELEMENE_BASE_URL = 'https://selemene.tryambakam.space';

export interface FetchOptions {
  api_key: string;
  base_url?: string;
  timeout_ms?: number;
  engines?: SelemeneEngineId[];
  fetchImpl?: typeof fetch;
}

export interface VedicLineageChartInput {
  lagna: number;
  positions: Record<string, number>;
}

export interface VedicLineageActivePeriods {
  md?: { planet: string };
  ad?: { planet: string };
  pd?: { planet: string };
}

export interface VedicLineageSubjectInput {
  id: string;
  chart: VedicLineageChartInput;
  chart_gender?: 'female' | 'male' | 'unspecified';
  active_periods?: VedicLineageActivePeriods;
}

export type FetchVedicLineageOptions = Omit<FetchOptions, 'engines'>;

/**
 * Fetch deterministic `noesis.vedic-lineage.v1` layers for one subject or a
 * two-subject synastry pair via `POST /api/v1/charts/vedic-lineage`.
 * Accepts derived sidereal longitudes only (zero raw birth data).
 */
export async function fetchVedicLineage(
  subjects: VedicLineageSubjectInput[],
  opts: FetchVedicLineageOptions,
): Promise<SelemeneEngineOutput> {
  const url = `${opts.base_url ?? SELEMENE_BASE_URL}/api/v1/charts/vedic-lineage`;
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), opts.timeout_ms ?? 30_000);
  const fetchImpl = opts.fetchImpl ?? fetch;
  const started = Date.now();
  try {
    const res = await fetchImpl(url, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-API-Key': opts.api_key,
      },
      body: JSON.stringify({ subjects }),
      signal: ctrl.signal,
    });
    clearTimeout(t);
    if (!res.ok) {
      const txt = await res.text().catch(() => '');
      return {
        engine_id: 'vedic-lineage',
        _error: `HTTP ${res.status}: ${txt.slice(0, 200)}`,
      } as SelemeneEngineOutput;
    }
    const data: unknown = await res.json();
    const record = data && typeof data === 'object' ? (data as Record<string, unknown>) : {};
    return {
      engine_id: 'vedic-lineage',
      result: data,
      witness_prompt: '',
      consciousness_level: 3,
      metadata: {
        calculation_time_ms: Date.now() - started,
        backend: typeof record.source === 'string' ? record.source : 'noesis-api',
        precision_achieved: 'deterministic',
        cached: false,
        timestamp: new Date().toISOString(),
        engine_version: typeof record.schema === 'string' ? record.schema : 'noesis.vedic-lineage.v1',
      },
      envelope_version: '1',
    };
  } catch (err: unknown) {
    clearTimeout(t);
    return {
      engine_id: 'vedic-lineage',
      _error: err instanceof Error ? err.message : String(err),
    } as SelemeneEngineOutput;
  }
}

async function callEngine(engineId: SelemeneEngineId, birthData: BirthData, opts: FetchOptions): Promise<SelemeneEngineOutput> {
  const url = `${opts.base_url ?? SELEMENE_BASE_URL}/api/v1/engines/${engineId}/calculate`;
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), opts.timeout_ms ?? 30_000);
  const fetchImpl = opts.fetchImpl ?? fetch;
  try {
    const res = await fetchImpl(url, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'X-API-Key': opts.api_key,
      },
      body: JSON.stringify({ birth_data: birthData }),
      signal: ctrl.signal,
    });
    clearTimeout(t);
    if (!res.ok) {
      const txt = await res.text().catch(() => '');
      return { engine_id: engineId, _error: `HTTP ${res.status}: ${txt.slice(0, 200)}` } as SelemeneEngineOutput;
    }
    const data: unknown = await res.json();
    return { ...(data as object), engine_id: engineId } as SelemeneEngineOutput;
  } catch (err: unknown) {
    clearTimeout(t);
    return { engine_id: engineId, _error: err instanceof Error ? err.message : String(err) } as SelemeneEngineOutput;
  }
}

export async function fetchAllEngines(birthData: BirthData, opts: FetchOptions): Promise<SelemeneEngineOutput[]> {
  const engines = opts.engines ?? Array.from(SELEMENE_ENGINE_IDS);
  const results = await Promise.all(engines.map((eId) => callEngine(eId, birthData, opts)));
  return results;
}

export async function loadSelemeneKey(): Promise<string | undefined> {
  if (process.env.SELEMENE_API_KEY) return process.env.SELEMENE_API_KEY;
  const { default: fs } = await import('node:fs');
  const { default: path } = await import('node:path');
  const { default: os } = await import('node:os');
  const envPath = path.join(os.homedir(), '.claude', '.env');
  if (!fs.existsSync(envPath)) return undefined;
  const txt = fs.readFileSync(envPath, 'utf-8');
  const match = txt.match(/^SELEMENE_API_KEY=(\S+)/m);
  if (match) {
    process.env.SELEMENE_API_KEY = match[1];
    return match[1];
  }
  return undefined;
}
