import { describe, it, expect } from 'vitest';
import { parseModeDoc } from './parser.js';
import { resolve } from 'node:path';

describe('parseModeDoc (file-based)', () => {
  it('parses a real mode document from disk', () => {
    const path = resolve(__dirname, 'fixtures/composite-dyad.md');
    const doc = parseModeDoc(path);
    expect(doc.frontmatter.mode).toBe('composite-dyad');
    expect(doc.frontmatter.pass_plan).toHaveLength(1);
    expect(doc.sections['pass-alpha-template']).toContain('This is the alpha prompt');
    expect(doc.lessons).toHaveLength(1);
  });

  it('resolves register variants from file', () => {
    const path = resolve(__dirname, 'fixtures/composite-dyad.md');
    const doc = parseModeDoc(path);
    const l1 = doc.frontmatter.register_variants?.l1_l3;
    expect(l1?.target_words).toEqual({ min: 8000, max: 10000 });
  });

  it('parses migrated partner-synastry and integrated-kundali-l0 jev_guardrail policy', () => {
    const l0 = parseModeDoc(resolve(__dirname, '../../modes/integrated-kundali-l0.md'));
    expect(l0.frontmatter.jev_guardrail).toBe('forecast-allowed');
    const ps = parseModeDoc(resolve(__dirname, '../../modes/partner-synastry.md'));
    expect(ps.frontmatter.mode).toBe('partner-synastry');
    expect(ps.frontmatter.subject_count).toEqual({ min: 2, max: 2 });
    expect(ps.frontmatter.pass_plan).toHaveLength(4);
  });

  it('parses all L1-L5 integrated kundali mode docs with canonical 12-pass spine and level gating', () => {
    const l0 = parseModeDoc(resolve(__dirname, '../../modes/integrated-kundali-l0.md'));
    const canonicalIds = l0.frontmatter.pass_plan.map((p) => p.id);
    expect(canonicalIds).toHaveLength(12);

    const levels = [
      { file: 'integrated-kundali-l1.md', level: 'L1', min: 8000, max: 12000, expectMandate: /plain language/i },
      { file: 'integrated-kundali-l2.md', level: 'L2', min: 10000, max: 14000, expectMandate: /never as pathology/i },
      { file: 'integrated-kundali-l3.md', level: 'L3', min: 12000, max: 16000, expectMandate: /Arudhas.*D10 Jupiter.*Gandanta.*Akshaya Tritiya/i },
      { file: 'integrated-kundali-l4.md', level: 'L4', min: 14000, max: 18000, expectMandate: /8-layer Dig\/Kala Chakra.*7-graha default vs 8-graha Visti/i },
      { file: 'integrated-kundali-l5.md', level: 'L5', min: 15000, max: 19000, expectMandate: /engine-certain.*mysteries unsolved/i },
    ] as const;

    for (const spec of levels) {
      const doc = parseModeDoc(resolve(__dirname, '../../modes', spec.file));
      expect(doc.frontmatter.report_level).toBe(spec.level);
      expect(doc.frontmatter.jev_guardrail).toBe('forecast-allowed');
      expect(doc.frontmatter.pass_plan.map((p) => p.id)).toEqual(canonicalIds);
      expect(doc.frontmatter.target_words).toEqual({ min: spec.min, max: spec.max });
      const mandatesText = doc.frontmatter.bridge_mandates.join(' ');
      expect(mandatesText).toMatch(/Parashara -> Jaimini/i);
      expect(mandatesText).toMatch(/Deterministic anchor precedence/i);
      expect(mandatesText).toMatch(spec.expectMandate);
      for (const pass of doc.frontmatter.pass_plan) {
        const tmpl = doc.sections[pass.template];
        expect(tmpl).toContain('{{engine_facts}}');
        expect(tmpl).toContain('{{engine_results}}');
      }
    }
  });

  it('enforces deterministic partner anchors, Parashara-to-Jaimini, Kala Chakra, Arudhas, and zero raw birth data in partner-synastry', () => {
    const ps = parseModeDoc(resolve(__dirname, '../../modes/partner-synastry.md'));
    const mandatesText = ps.frontmatter.bridge_mandates.join('\n');
    expect(mandatesText).toContain('deterministic_partner_anchors_win_on_conflict');
    expect(mandatesText).toMatch(/Parashara -> Jaimini/i);
    expect(mandatesText).toMatch(/Kala Chakra AK<->DK asymmetry/i);
    expect(mandatesText).toMatch(/cross-chart Arudha locks/i);
    expect(mandatesText).toMatch(/female-chart/i);
    expect(mandatesText).toMatch(/Zero raw birth data/i);
    for (const pass of ps.frontmatter.pass_plan) {
      const tmpl = ps.sections[pass.template];
      expect(tmpl).toContain('{{engine_facts}}');
      expect(tmpl).toContain('{{engine_results}}');
    }
  });
});
