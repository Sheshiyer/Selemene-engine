// Pattern memory in one JSON Lines file, for offline runs and trials.
// No service and no embeddings: retrieval ranks by shared words. It exists so
// the extract → store → retrieve loop can be run and measured on one machine
// before anything is deployed.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import type { ExtractedPattern } from './types.js';
import type { PatternVectorStore, PatternVectorStoreResult } from './vector-store.js';
import type { PatternVectorRetriever, RetrievalFilters, RetrievedPattern } from './retrieval.js';

/** A stored pattern, with the label of the run it came from. */
export interface StoredPattern extends ExtractedPattern {
  run?: string;
}

export interface FilePatternStoreOptions {
  /** Label of the run that upserts. Patterns are keyed by run and pattern id. */
  run?: string;
  /** Leave this run's own patterns out of retrieval (a run should not retrieve itself). */
  excludeRun?: string;
}

const STOP_WORDS = new Set([
  'the', 'and', 'for', 'with', 'that', 'this', 'from', 'into', 'are', 'was', 'were', 'has', 'have', 'had',
  'not', 'but', 'its', 'their', 'your', 'you', 'our', 'they', 'them', 'his', 'her', 'she', 'him', 'who',
  'what', 'when', 'where', 'which', 'while', 'than', 'then', 'there', 'here', 'also', 'each', 'both',
  'can', 'may', 'will', 'one', 'two', 'all', 'any', 'more', 'most', 'some', 'such', 'only', 'over',
  'subject', 'redacted',
]);

function words(text: string): Set<string> {
  return new Set(
    text.toLowerCase().split(/[^a-z0-9']+/).filter((w) => w.length >= 3 && !STOP_WORDS.has(w)),
  );
}

function overlap(a: Set<string>, b: Set<string>): number {
  if (a.size === 0 || b.size === 0) return 0;
  let shared = 0;
  for (const w of a) if (b.has(w)) shared += 1;
  return shared / Math.sqrt(a.size * b.size);
}

function matches(p: StoredPattern, f: RetrievalFilters): boolean {
  const m = p.metadata;
  if (f.mode && m.mode !== f.mode) return false;
  if (f.report_level && m.report_level !== f.report_level) return false;
  if (f.language && (m.language ?? 'en') !== f.language) return false;
  if (f.relationship_type && m.relationship_type !== f.relationship_type) return false;
  if (f.kind && p.kind !== f.kind) return false;
  if (f.version && m.version !== f.version) return false;
  if (f.systems?.length && !f.systems.some((s) => m.systems.includes(s))) return false;
  return true;
}

export class FilePatternStore implements PatternVectorStore, PatternVectorRetriever {
  /** How many patterns the last `retrieveSimilar` call returned. */
  lastRetrieved = 0;

  constructor(
    private readonly path: string,
    private readonly opts: FilePatternStoreOptions = {},
  ) {}

  /** Every stored pattern. A missing file is an empty store. */
  read(): StoredPattern[] {
    if (!existsSync(this.path)) return [];
    return readFileSync(this.path, 'utf8')
      .split('\n')
      .filter((line) => line.trim())
      .map((line) => JSON.parse(line) as StoredPattern);
  }

  async upsertPatterns(patterns: ExtractedPattern[]): Promise<PatternVectorStoreResult> {
    if (patterns.length === 0) return { upserted: 0, skipped: 0 };
    const run = this.opts.run;
    const key = (p: StoredPattern) => `${p.run ?? ''}\u0000${p.id}`;
    const byKey = new Map(this.read().map((p) => [key(p), p]));
    for (const p of patterns) {
      const stored: StoredPattern = run ? { ...p, run } : { ...p };
      byKey.set(key(stored), stored);
    }
    mkdirSync(dirname(this.path), { recursive: true, mode: 0o700 });
    writeFileSync(this.path, `${[...byKey.values()].map((p) => JSON.stringify(p)).join('\n')}\n`, { mode: 0o600 });
    return { upserted: patterns.length, skipped: 0 };
  }

  async retrieveSimilar(query: string, filters: RetrievalFilters = {}, limit = 5): Promise<RetrievedPattern[]> {
    const q = words(query);
    const seen = new Set<string>();
    const ranked = this.read()
      .filter((p) => !this.opts.excludeRun || p.run !== this.opts.excludeRun)
      .filter((p) => matches(p, filters))
      .map((p) => ({ p, score: overlap(q, words(p.text)) }))
      .filter((r) => r.score > 0)
      .sort((a, b) => b.score - a.score || b.p.source_rubric_score - a.p.source_rubric_score)
      .filter((r) => (seen.has(r.p.text) ? false : (seen.add(r.p.text), true)))
      .slice(0, limit)
      .map((r) => ({
        text: r.p.text,
        score: Number(r.score.toFixed(4)),
        metadata: { ...r.p.metadata, kind: r.p.kind, source_section_id: r.p.source_section_id },
      }));
    this.lastRetrieved = ranked.length;
    return ranked;
  }
}
