import { describe, it, expect, vi } from 'vitest';
import { fetchAllEngines, fetchVedicLineage, SELEMENE_BASE_URL, type BirthData, type VedicLineageSubjectInput } from './fetcher.js';
import { fetchVedicLineage as exportedFetchVedicLineage } from '../index.js';

describe('fetchAllEngines', () => {
  it('returns engine results when all engines respond', async () => {
    const birthData: BirthData = {
      date: '1990-01-01',
      time: '12:00',
      timezone: 'Asia/Kolkata',
      latitude: 12.9716,
      longitude: 77.5946,
      name: 'Test',
    };

    const fakeFetch = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => ({ engine_id: 'panchanga', result: { tithi_name: 'Test' } }),
    });

    const results = await fetchAllEngines(birthData, {
      api_key: 'test-key',
      base_url: 'http://localhost:9999',
      timeout_ms: 1000,
      engines: ['panchanga'],
      fetchImpl: fakeFetch as unknown as typeof fetch,
    });

    expect(results).toHaveLength(1);
    expect(results[0].engine_id).toBe('panchanga');
    expect(fakeFetch).toHaveBeenCalledWith(
      'http://localhost:9999/api/v1/engines/panchanga/calculate',
      expect.objectContaining({
        method: 'POST',
        headers: expect.objectContaining({ 'X-API-Key': 'test-key', 'Content-Type': 'application/json' }),
      })
    );
  });

  it('returns _error for failed engine calls', async () => {
    const fakeFetch = vi.fn().mockResolvedValue({
      ok: false,
      text: async () => 'boom',
    });

    const results = await fetchAllEngines(
      { date: '1990-01-01', timezone: 'UTC', latitude: 0, longitude: 0 },
      { api_key: 'k', engines: ['panchanga'], fetchImpl: fakeFetch as unknown as typeof fetch }
    );

    expect(results[0]._error).toContain('boom');
  });
});

describe('fetchVedicLineage', () => {
  const sampleSubjects: VedicLineageSubjectInput[] = [
    {
      id: 'partner-a',
      chart: {
        lagna: 222.1,
        positions: { Sun: 135, Moon: 119.5, Mars: 3.6, Mercury: 124.5, Jupiter: 95, Venus: 32, Saturn: 298.2, Rahu: 269, Ketu: 89 },
      },
      chart_gender: 'female',
    },
  ];

  it('posts derived longitudes to /api/v1/charts/vedic-lineage and returns a vedic-lineage SelemeneEngineOutput', async () => {
    expect(exportedFetchVedicLineage).toBe(fetchVedicLineage);
    const fakePayload = {
      schema: 'noesis.vedic-lineage.v1',
      source: 'local-computation',
      default_karaka_scheme: '7-graha',
      profiles: [{ id: 'partner-a', lagna: { sign: 7, longitude: 222.1 } }],
    };
    const fakeFetch = vi.fn().mockResolvedValue({
      ok: true,
      json: async () => fakePayload,
    });

    const out = await fetchVedicLineage(sampleSubjects, {
      api_key: 'test-key',
      base_url: 'http://localhost:9999',
      timeout_ms: 1000,
      fetchImpl: fakeFetch as unknown as typeof fetch,
    });

    expect(out.engine_id).toBe('vedic-lineage');
    expect(out._error).toBeUndefined();
    expect(out.result).toEqual(fakePayload);
    expect(out.metadata.engine_version).toBe('noesis.vedic-lineage.v1');
    expect(fakeFetch).toHaveBeenCalledWith(
      'http://localhost:9999/api/v1/charts/vedic-lineage',
      expect.objectContaining({
        method: 'POST',
        headers: expect.objectContaining({ 'X-API-Key': 'test-key', 'Content-Type': 'application/json' }),
        body: JSON.stringify({ subjects: sampleSubjects }),
      }),
    );
  });

  it('returns _error cleanly on HTTP error or network failure', async () => {
    const httpErrFetch = vi.fn().mockResolvedValue({
      ok: false,
      status: 422,
      text: async () => 'validation failed',
    });
    const r1 = await fetchVedicLineage(sampleSubjects, {
      api_key: 'k',
      fetchImpl: httpErrFetch as unknown as typeof fetch,
    });
    expect(r1.engine_id).toBe('vedic-lineage');
    expect(r1._error).toContain('HTTP 422');
    expect(r1._error).toContain('validation failed');

    const netErrFetch = vi.fn().mockRejectedValue(new Error('network timeout'));
    const r2 = await fetchVedicLineage(sampleSubjects, {
      api_key: 'k',
      fetchImpl: netErrFetch as unknown as typeof fetch,
    });
    expect(r2.engine_id).toBe('vedic-lineage');
    expect(r2._error).toContain('network timeout');
  });
});
