import { describe, it, expect } from 'vitest';
import { parseModeDoc } from './parser.js';
import { resolve } from 'node:path';
import { blockViolations, leakageGate } from '../orchestrator/leakage-gate.js';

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

  it('parses all L1-L5 integrated kundali mode docs with canonical 12-pass spine, reconciled word targets, and level gating', () => {
    const l0 = parseModeDoc(resolve(__dirname, '../../modes/integrated-kundali-l0.md'));
    const canonicalIds = l0.frontmatter.pass_plan.map((p) => p.id);
    expect(canonicalIds).toHaveLength(12);

    const levels = [
      { file: 'integrated-kundali-l1.md', level: 'L1', min: 8000, max: 12000, expectMandate: /plain language/i, hasL4L5: false },
      { file: 'integrated-kundali-l2.md', level: 'L2', min: 10000, max: 14000, expectMandate: /never as pathology/i, hasL4L5: false },
      { file: 'integrated-kundali-l3.md', level: 'L3', min: 12000, max: 16000, expectMandate: /Arudhas.*D10 Jupiter.*Gandanta.*Akshaya Tritiya/i, hasL4L5: true },
      { file: 'integrated-kundali-l4.md', level: 'L4', min: 14000, max: 18000, expectMandate: /8-layer Dig\/Kala Chakra.*7-graha default vs 8-graha Visti/i, hasL4L5: true },
      { file: 'integrated-kundali-l5.md', level: 'L5', min: 20000, max: 28000, expectMandate: /engine-certain.*mysteries unsolved/i, hasL4L5: true },
    ] as const;

    for (const spec of levels) {
      const doc = parseModeDoc(resolve(__dirname, '../../modes', spec.file));
      expect(doc.frontmatter.report_level).toBe(spec.level);
      expect(doc.frontmatter.jev_guardrail).toBe('forecast-allowed');
      expect(doc.frontmatter.pass_plan.map((p) => p.id)).toEqual(canonicalIds);
      expect(doc.frontmatter.target_words).toEqual({ min: spec.min, max: spec.max });
      const passSum = doc.frontmatter.pass_plan.reduce((acc, p) => acc + p.target_words, 0);
      expect(passSum).toBeGreaterThanOrEqual(spec.min);
      expect(passSum).toBeLessThanOrEqual(spec.max);
      expect(Boolean(doc.frontmatter.register_variants?.l4_l5)).toBe(spec.hasL4L5);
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

  it('enforces deterministic partner anchors, Parashara-to-Jaimini, Kala Chakra, Arudhas, zero raw birth data, and zero leakage tokens in partner-synastry', () => {
    const ps = parseModeDoc(resolve(__dirname, '../../modes/partner-synastry.md'));
    const mandatesText = ps.frontmatter.bridge_mandates.join('\n');
    expect(mandatesText).toMatch(/Deterministic partner anchors always override conflicting narrative/i);
    expect(mandatesText).not.toContain('deterministic_partner_anchors_win_on_conflict');
    expect(mandatesText).toMatch(/Parashara -> Jaimini/i);
    expect(mandatesText).toMatch(/Kala Chakra AK<->DK asymmetry/i);
    expect(mandatesText).toMatch(/cross-chart Arudha locks/i);
    expect(mandatesText).toMatch(/female-chart/i);
    expect(mandatesText).toMatch(/Zero raw birth data/i);

    // Every rendered template prose & mandate must be free of leakage-gate block tokens once slots are filled.
    expect(blockViolations(leakageGate(mandatesText))).toEqual([]);
    for (const pass of ps.frontmatter.pass_plan) {
      const tmpl = ps.sections[pass.template];
      expect(tmpl).toContain('{{engine_facts}}');
      expect(tmpl).toContain('{{engine_results}}');
      const substituted = tmpl.replace(/\{\{\w+\}\}/g, 'Sample Value');
      expect(blockViolations(leakageGate(substituted))).toEqual([]);
    }
  });
});
