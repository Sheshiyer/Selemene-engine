import { describe, it, expect } from 'vitest';
import { existsSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { runDyadSynastry } from './dyad-synastry-runner.js';
import type { SelemeneEngineOutput } from '../src/index.js';

const meta = {
  calculation_time_ms: 1,
  backend: 'synthetic',
  precision_achieved: 'deterministic',
  cached: false,
  timestamp: '2026-12-27T00:00:00Z',
  engine_version: '1',
};

function makeEngine(engine_id: SelemeneEngineOutput['engine_id'], result: unknown): SelemeneEngineOutput {
  return {
    engine_id,
    result,
    witness_prompt: '',
    consciousness_level: 3,
    metadata: meta,
    envelope_version: '1',
  };
}

describe('runDyadSynastry', () => {
  it('runs a 4-pass partner-synastry reading with vedic-lineage anchors, both subjects surfaced, zero raw birth data, and labels the stub run so it cannot verify', async () => {
    const outDir = mkdtempSync(join(tmpdir(), 'dyad-synastry-test-'));
    try {
      const subjectAEngines: SelemeneEngineOutput[] = [
        makeEngine('panchanga', { nakshatra_name: 'Ashwini', tithi_name: 'Shukla Tritiya' }),
        makeEngine('vimshottari', { current_period: { mahadasha: { planet: 'Jupiter' }, antardasha: { planet: 'Saturn' } } }),
        makeEngine('human-design', { hd_type: 'Generator', profile: '2/4', authority: 'Sacral', active_channels: ['43-23'] }),
      ];
      const subjectBEngines: SelemeneEngineOutput[] = [
        makeEngine('panchanga', { nakshatra_name: 'Bharani', tithi_name: 'Krishna Panchami' }),
        makeEngine('vimshottari', { current_period: { mahadasha: { planet: 'Venus' }, antardasha: { planet: 'Mercury' } } }),
        makeEngine('human-design', { hd_type: 'Projector', profile: '5/1', authority: 'Splenic', active_channels: ['20-34'] }),
      ];
      const lineageBundle = makeEngine('vedic-lineage', {
        schema: 'noesis.vedic-lineage.v1',
        default_karaka_scheme: '7-graha',
        profiles: [
          {
            id: 'partner-a',
            lagna: { sign: 7, degree: 12.1 },
            karakas_default_7: { roles: { AK: { body: 'Saturn', sign: 9 }, DK: { body: 'Mercury', sign: 4 } } },
            arudhas_parashara_jaimini: { AL: { jaimini: { sign: 4, house: 10 } }, UL: { jaimini: { sign: 1, house: 7 } } },
          },
          {
            id: 'partner-b',
            lagna: { sign: 1, degree: 8.5 },
            karakas_default_7: { roles: { AK: { body: 'Jupiter', sign: 3 }, DK: { body: 'Venus', sign: 1 } } },
            arudhas_parashara_jaimini: { AL: { jaimini: { sign: 9, house: 9 } }, UL: { jaimini: { sign: 6, house: 6 } } },
          },
        ],
        kala_chakra_synastry: {
          default_7_graha: {
            scheme: '7-graha',
            asymmetry: 'one-sided',
            links: [
              { from_subject: 'partner-a', to_subject: 'partner-b', status: 'available', ak: { body: 'Saturn', sign: 9 }, dk: { body: 'Venus', sign: 1 }, anchored: false },
            ],
          },
        },
        cross_chart_arudhas: [
          { from_subject: 'partner-a', to_subject: 'partner-b', arudha: 'AL', sign: 4, in_partner_house: 4 },
        ],
        longevity_selector: { status: 'spec-only-not-emitted', guardrail: 'non-medical-non-mortality' },
      });

      const res = await runDyadSynastry({
        pairId: 'synthetic-pair-01',
        subjects: [
          { id: 'partner-a', name: 'Alice', role: 'partner', engineResults: subjectAEngines },
          { id: 'partner-b', name: 'Bob', role: 'partner', engineResults: subjectBEngines },
        ],
        relationshipContext: {
          type: 'unmarried-partners',
          mapping_goal: 'Compare structural and energetic patterns descriptively.',
          sensitivity_level: 'medium',
        },
        vedicLineageOutput: lineageBundle,
        consciousnessLevel: 3,
        outputDir: outDir,
      });

      expect(res.mode).toBe('partner-synastry');
      expect(res.passes).toHaveLength(4);
      expect(res.passes.map((p) => p.id)).toEqual(['opening', 'structural-compatibility', 'energetic-dance', 'synthesis']);
      // No `llm` and no `live`: the prose is stub filler. Every gate passes, and
      // the run still fails final verification because it says what it is.
      expect(res.llmMode).toBe('stub');
      expect(res.verification.passed).toBe(false);
      expect(res.verification.blockers).toEqual(['llm:stub']);

      // Both subjects' deterministic anchors surfaced with accurate attribution
      expect(res.assembled).toContain('Alice');
      expect(res.assembled).toContain('Bob');
      expect(res.assembled).toContain('Scorpio Lagna');
      expect(res.assembled).toContain('Taurus Lagna');
      expect(res.assembled).toContain('Ashwini');
      expect(res.assembled).toContain('Bharani');
      expect(res.assembled).toContain('Generator');
      expect(res.assembled).toContain('Projector');
      for (const pass of res.passes) {
        expect(pass.rubric.anchor_contradiction_gate).toBe('pass');
        expect(pass.rubric.guardrail_gate).toBe('pass');
        expect(pass.rubric.placeholder_gate).toBe('pass');
      }

      // Zero raw birth dates or coordinates in assembled reading
      expect(res.assembled).not.toMatch(/\b(?:19|20)\d{2}-\d{2}-\d{2}\b/);
      expect(res.assembled).not.toMatch(/\blatitude\b|\blongitude\b/i);

      // Output files & source pack written cleanly
      expect(res.sourcePack).toBeDefined();
      expect(existsSync(join(outDir, 'reading.md'))).toBe(true);
      expect(existsSync(join(outDir, 'dyad-result.json'))).toBe(true);
      expect(existsSync(res.sourcePack!.paths.manifest)).toBe(true);
      const manifest = JSON.parse(readFileSync(res.sourcePack!.paths.manifest, 'utf8'));
      expect(manifest.person_id).toBe('synthetic-pair-01');
      expect(manifest.llm_mode).toBe('stub');
      expect(JSON.parse(readFileSync(join(outDir, 'dyad-result.json'), 'utf8')).llm_mode).toBe('stub');
      expect(manifest.quality.gate_status).toBe('ready');
    } finally {
      rmSync(outDir, { recursive: true, force: true });
    }
  });
});
