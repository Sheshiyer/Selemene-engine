import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, describe, expect, it } from 'vitest';
import { LabelMap, labelBatch, resolveLoopPaths } from './loop-env.js';

describe('research loop labels', () => {
  let dir: string | undefined;
  afterEach(() => {
    if (dir) rmSync(dir, { recursive: true, force: true });
  });

  it('writes people as labels, keeps the name map in its own file, and has no default directories', () => {
    dir = mkdtempSync(join(tmpdir(), 'loop-labels-'));
    const mapPath = join(dir, 'private', 'label-map.json');
    const labels = LabelMap.load(mapPath);

    // Made-up people. The third is the first again, typed differently.
    const batch = labelBatch(
      [
        { name: 'Example Person', date: '1990-01-01' },
        { name: 'Another Example', date: '1991-02-02' },
        { name: ' example  PERSON ', date: '1990-01-01' },
      ],
      labels,
    );
    labels.save();

    expect(batch.map((p) => p.name)).toEqual(['subject01', 'subject02', 'subject01']);
    // What the loop serialises from a batch row carries no name, in any field.
    expect(JSON.stringify(batch)).not.toMatch(/example|another/i);
    // The map survives a reload, so a later run gives the same person the same label.
    expect(LabelMap.load(mapPath).labelFor('Another Example')).toBe('subject02');

    expect(() => resolveLoopPaths(['node', 'loop'], {})).toThrow(/no default/);
  });
});
