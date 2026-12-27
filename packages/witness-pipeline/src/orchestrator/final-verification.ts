import type { PassResult } from './integrated.js';
import fs from 'node:fs';

/** Where a run's prose came from: a real model (`live`) or filler from a stub (`stub`). */
export type LlmMode = 'live' | 'stub';

/** The blocker a stub run always carries. */
export const STUB_BLOCKER = 'llm:stub';

export interface FinalVerificationInput {
  passes: PassResult[];
  pdfPath?: string;
  /** What produced the prose. A `stub` run never passes: filler is not a reading. */
  llmMode?: LlmMode;
}

export interface FinalVerificationResult {
  passed: boolean;
  blockers: string[];
}

export function runFinalVerification(input: FinalVerificationInput): FinalVerificationResult {
  const blockers: string[] = [];
  for (const pass of input.passes) {
    const r = pass.rubric;
    if (r.placeholder_gate === 'fail') blockers.push(`${pass.id}:placeholder_gate`);
    if (r.chart_fidelity_gate === 'fail') blockers.push(`${pass.id}:chart_fidelity_gate`);
    if (r.guardrail_gate === 'fail') blockers.push(`${pass.id}:guardrail_gate`);
    if (r.anchor_contradiction_gate === 'fail') blockers.push(`${pass.id}:anchor_contradiction_gate`);
    if (r.leakage_gate === 'fail') blockers.push(`${pass.id}:leakage_gate`);
    if (pass.jev?.blocked) blockers.push(`${pass.id}:jev_blocked`);
  }
  if (input.pdfPath && !fs.existsSync(input.pdfPath)) {
    blockers.push('pdf:missing');
  }
  if (input.llmMode === 'stub') blockers.push(STUB_BLOCKER);
  return { passed: blockers.length === 0, blockers };
}
