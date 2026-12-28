import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { FilePatternStore } from './file-store.js';
import type { ExtractedPattern } from './types.js';

function pattern(id: string, text: string, score = 0.9): ExtractedPattern {
  return {
    id,
    text,
    kind: 'convergence',
    source_section_id: id,
    source_rubric_score: score,
    metadata: { mode: 'partner-synastry', report_level: 'L2', language: 'en', systems: ['vedic'], source: 'post-report-extraction', version: '1' },
  };
}

describe('FilePatternStore', () => {
  let dir: string | undefined;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
  });

  it('stores patterns per run and retrieves the closest ones from other runs', async () => {
    dir = mkdtempSync(join(tmpdir(), 'pattern-store-'));
    const file = join(dir, 'patterns.jsonl');

    await new FilePatternStore(file, { run: 'subject01' }).upsertPatterns([
      pattern('opening', 'Saturn in the tenth house steadies a slow public vocation.'),
      pattern('timeline', 'A Jupiter period widens teaching and travel.'),
    ]);
    const second = new FilePatternStore(file, { run: 'subject02', excludeRun: 'subject02' });
    await expect(second.upsertPatterns([pattern('opening', 'Venus period softens the tenth house vocation.')]))
      .resolves.toEqual({ upserted: 1, skipped: 0 });
    // Same run and id again replaces, it does not duplicate.
    await second.upsertPatterns([pattern('opening', 'Venus period softens the tenth house vocation.')]);
    expect(second.read()).toHaveLength(3);

    const hits = await second.retrieveSimilar('Saturn tenth house vocation', { mode: 'partner-synastry' }, 5);
    expect(hits.map((h) => h.text)).toEqual(['Saturn in the tenth house steadies a slow public vocation.']);
    expect(second.lastRetrieved).toBe(1);

    await expect(second.retrieveSimilar('Saturn tenth house', { mode: 'family-penta' })).resolves.toEqual([]);
    await expect(new FilePatternStore(join(dir, 'missing.jsonl')).retrieveSimilar('anything')).resolves.toEqual([]);
  });
});
