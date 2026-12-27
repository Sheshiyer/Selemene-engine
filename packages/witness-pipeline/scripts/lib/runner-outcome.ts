/**
 * Reading what `solo-l0-runner.ts` left behind, whatever its exit code.
 *
 * The runner exits 1 whenever final verification fails, after it has written
 * its artifacts and printed its summary. Without `--live` that is every run:
 * the prose is stub filler, and verification blocks it with `llm:stub`. A
 * caller that treats any non-zero exit as a crash would record every stub run
 * as an error.
 */
import { STUB_BLOCKER } from '../../src/orchestrator/final-verification.js';

export interface RunnerSummary {
  verification?: string;
  blockers?: string[];
  llm_mode?: string;
  [key: string]: unknown;
}

/**
 * `passed`: a live run that verified.
 * `stub`: every gate passed, but the prose is stub filler, so it is not a reading.
 * `failed`: a gate failed, or the run left no summary.
 */
export type RunOutcome = 'passed' | 'stub' | 'failed';

/** The JSON the runner prints after `=== SUMMARY ===`, or null if there is none. */
export function parseRunnerSummary(stdout: string): RunnerSummary | null {
  const match = stdout.match(/=== SUMMARY ===\s*(\{[\s\S]*?\n\})/);
  if (!match) return null;
  try {
    return JSON.parse(match[1]) as RunnerSummary;
  } catch {
    return null;
  }
}

/**
 * `ranLive` is whether the caller asked the runner for `--live`. Without it the
 * run is a stub run whatever the summary says: a runner from before the stub
 * label still reports `PASS` for one.
 */
export function runOutcome(summary: RunnerSummary | null, ranLive: boolean): RunOutcome {
  if (!summary) return 'failed';
  const blockers = summary.blockers ?? [];
  const gatesPassed =
    summary.verification === 'PASS' ||
    (blockers.length > 0 && blockers.every((b) => b === STUB_BLOCKER));
  if (!gatesPassed) return 'failed';
  const stub = !ranLive || summary.llm_mode === 'stub' || blockers.includes(STUB_BLOCKER);
  return stub ? 'stub' : 'passed';
}
