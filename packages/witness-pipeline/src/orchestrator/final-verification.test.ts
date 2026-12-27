import { describe, it, expect } from 'vitest';
import { runFinalVerification } from './final-verification.js';
import type { PassResult } from './integrated.js';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const failingPass = {
  id: 'opening',
  rubric: { placeholder_gate: 'fail', chart_fidelity_gate: 'pass' },
} as unknown as PassResult;

const passingPass = {
  id: 'opening',
  rubric: { placeholder_gate: 'pass', chart_fidelity_gate: 'pass' },
} as unknown as PassResult;

describe('runFinalVerification', () => {
  it('fails when any section has placeholder_gate fail', () => {
    const result = runFinalVerification({ passes: [failingPass], pdfPath: 'does-not-exist.pdf' });
    expect(result.passed).toBe(false);
    expect(result.blockers).toContain('opening:placeholder_gate');
  });

  it('passes when all gates pass and pdf exists', () => {
    const tmpPdf = path.join(os.tmpdir(), 'selemene-test.pdf');
    fs.writeFileSync(tmpPdf, '%PDF-1.4 test');
    const result = runFinalVerification({ passes: [passingPass], pdfPath: tmpPdf });
    fs.unlinkSync(tmpPdf);
    expect(result.passed).toBe(true);
  });

  it('fails when any section has anchor_contradiction_gate fail', () => {
    const contradictedPass = {
      id: 'vedic-foundation',
      rubric: {
        placeholder_gate: 'pass',
        chart_fidelity_gate: 'pass',
        anchor_contradiction_gate: 'fail',
        anchor_contradictions: ['lagna_contradiction: prose asserts "gemini" but deterministic lagna is "scorpio"'],
      },
    } as unknown as PassResult;
    const result = runFinalVerification({ passes: [contradictedPass] });
    expect(result.passed).toBe(false);
    expect(result.blockers).toContain('vedic-foundation:anchor_contradiction_gate');
  });

  it('fails when the prose came from a stub LLM, even with every gate passing', () => {
    expect(runFinalVerification({ passes: [passingPass], llmMode: 'live' }).passed).toBe(true);
    const result = runFinalVerification({ passes: [passingPass], llmMode: 'stub' });
    expect(result.passed).toBe(false);
    expect(result.blockers).toEqual(['llm:stub']);
  });

  it('fails when any section has leakage_gate fail', () => {
    const leakedPass = {
      id: 'opening',
      rubric: {
        placeholder_gate: 'pass',
        chart_fidelity_gate: 'pass',
        leakage_gate: 'fail',
      },
    } as unknown as PassResult;
    const result = runFinalVerification({ passes: [leakedPass] });
    expect(result.passed).toBe(false);
    expect(result.blockers).toContain('opening:leakage_gate');
  });

  it('fails when any section has guardrail_gate fail even without Jev', () => {
    const guardrailFailPass = {
      id: 'master-timeline',
      rubric: {
        placeholder_gate: 'pass',
        chart_fidelity_gate: 'pass',
        guardrail_gate: 'fail',
        guardrail_violations: ['\\bwill\\s+die\\b'],
      },
    } as unknown as PassResult;
    const result = runFinalVerification({ passes: [guardrailFailPass] });
    expect(result.passed).toBe(false);
    expect(result.blockers).toContain('master-timeline:guardrail_gate');
  });
});
