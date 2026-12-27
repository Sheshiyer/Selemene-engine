import { describe, it, expect } from 'vitest';
import { createSourcePack } from './factory.js';
import type { SelemeneEngineOutput } from '../index.js';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

function makeEngine(id: string, deterministic = true, error?: string): SelemeneEngineOutput {
  return {
    engine_id: id as SelemeneEngineOutput['engine_id'],
    result: {},
    witness_prompt: 'x',
    consciousness_level: 2,
    metadata: {
      calculation_time_ms: 1,
      backend: deterministic ? 'native' : 'ts',
      precision_achieved: 'standard',
      cached: false,
      timestamp: '2026-06-22T00:00:00Z',
      engine_version: '1',
    },
    envelope_version: '1',
    _error: error,
  };
}

// NOTE: These tests exercise SourcePack manifest quality (facts_count/gate_status/pattern_learning).
// They do NOT construct raw SectionRubric objects. chart_fidelity_score (added in Task 1)
// lives on per-section rubrics, not here. Source pack path remains unaffected.
describe('createSourcePack', () => {
  it('creates a manifest and reflection questions', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'witness-pack-'));
    try {
      const engines: SelemeneEngineOutput[] = [
        makeEngine('panchanga'),
        makeEngine('vimshottari'),
        makeEngine('human-design'),
      ];
      const pack = await createSourcePack({
        personId: 'test-person',
        readingMarkdown: '# Reading',
        engineResults: engines,
        outputDir: dir,
      });
      expect(pack.manifest.person_id).toBe('test-person');
      expect(pack.manifest.quality.facts_count).toBe(3);
      expect(pack.manifest.quality.gate_status).toBe('ready');
      expect(pack.reflectionQuestions.length).toBeGreaterThan(0);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('blocks when fewer than 3 deterministic engines', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'witness-pack-'));
    try {
      const pack = await createSourcePack({
        personId: 'test-person',
        readingMarkdown: '# Reading',
        engineResults: [makeEngine('panchanga')],
        outputDir: dir,
      });
      expect(pack.manifest.quality.gate_status).toBe('blocked');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('stores pattern learning provenance when provided', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'source-pack-learning-'));
    try {
      const pack = await createSourcePack({
        personId: 'p1',
        readingMarkdown: 'reading text',
        engineResults: [makeEngine('panchanga'), makeEngine('vimshottari'), makeEngine('human-design')],
        outputDir: dir,
        patternLearning: { extracted: 2, upserted: 1, skipped: 1 },
      });

      expect(pack.manifest.quality.pattern_learning).toEqual({ extracted: 2, upserted: 1, skipped: 1 });
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('includes report_level in manifest', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'source-pack-level-'));
    try {
      const pack = await createSourcePack({
        personId: 'p1',
        readingMarkdown: '# Test',
        engineResults: [],
        outputDir: dir,
        reportLevel: 'L0',
      });

      expect(pack.manifest.report_level).toBe('L0');
      const written = JSON.parse(readFileSync(pack.paths.manifest, 'utf-8'));
      expect(written.report_level).toBe('L0');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('records the report level chosen for the run', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'source-pack-level-'));
    try {
      const pack = await createSourcePack({
        personId: 'p1',
        readingMarkdown: '# Test',
        engineResults: [],
        outputDir: dir,
        reportLevel: 'L2',
      });

      expect(pack.manifest.report_level).toBe('L2');
      expect(JSON.parse(readFileSync(pack.paths.manifest, 'utf-8')).report_level).toBe('L2');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('only accepts known report levels', () => {
    // Compile-time check; `pnpm typecheck` fails if an unknown level type-checks.
    // @ts-expect-error 'L9' is not a ReportLevel
    const input: Parameters<typeof createSourcePack>[0] = { personId: 'p1', readingMarkdown: '', engineResults: [], outputDir: '', reportLevel: 'L9' };
    expect(input.reportLevel).toBe('L9');
  });

  it('defaults report_level to L3', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'source-pack-level-'));
    try {
      const pack = await createSourcePack({
        personId: 'p1',
        readingMarkdown: '# Test',
        engineResults: [],
        outputDir: dir,
      });

      expect(pack.manifest.report_level).toBe('L3');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });

  it('persists optional language in manifest when supplied', async () => {
    const dir = mkdtempSync(join(tmpdir(), 'source-pack-lang-'));
    try {
      const pack = await createSourcePack({
        personId: 'p1',
        readingMarkdown: '# Test',
        engineResults: [makeEngine('panchanga'), makeEngine('vimshottari'), makeEngine('human-design')],
        outputDir: dir,
        language: 'fr',
        reportLevel: 'L3',
      });

      expect(pack.manifest.language).toBe('fr');
      expect(pack.manifest.report_level).toBe('L3');
      const written = JSON.parse(readFileSync(pack.paths.manifest, 'utf-8'));
      expect(written.language).toBe('fr');
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
});
