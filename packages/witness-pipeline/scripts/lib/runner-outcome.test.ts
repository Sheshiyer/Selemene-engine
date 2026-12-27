import { describe, expect, it } from 'vitest';
import { parseRunnerSummary, runOutcome } from './runner-outcome.js';

describe('runOutcome', () => {
  it('counts a stub run whose gates passed as stub, not as passed, failed or an error', () => {
    // What the runner prints before it exits 1 on a run without --live.
    const stdout = [
      "Final verification: FAIL [ 'llm:stub' ]",
      '',
      '=== SUMMARY ===',
      JSON.stringify({ llm_mode: 'stub', verification: 'FAIL', blockers: ['llm:stub'], source_pack: { facts: 3 } }, null, 2),
      '',
    ].join('\n');
    expect(runOutcome(parseRunnerSummary(stdout), false)).toBe('stub');

    // A runner from before the stub label reports PASS for a stub run.
    expect(runOutcome({ verification: 'PASS', blockers: [] }, false)).toBe('stub');
    // A real gate failure is still a failure, with or without the stub label.
    expect(
      runOutcome({ llm_mode: 'stub', verification: 'FAIL', blockers: ['opening:placeholder_gate', 'llm:stub'] }, false),
    ).toBe('failed');
    expect(runOutcome({ llm_mode: 'live', verification: 'PASS', blockers: [] }, true)).toBe('passed');
    expect(runOutcome(parseRunnerSummary('the runner crashed before its summary'), true)).toBe('failed');
  });
});
