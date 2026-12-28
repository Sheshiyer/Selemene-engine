#!/usr/bin/env node
// Group research loop: put the corpus's group readings, and its one-person
// hologenetic readings, through the mode documents that fit them, and say
// plainly which readings have no fitting one.
//
// Usage:
//   tsx scripts/group-research-loop.ts --corpus=<dir> --out=<dir>
//        [--inputs-dir=<dir>] [--reference-hd] [--live] [--patterns=<file.jsonl>] [--label-map=<file>]
//
//   --corpus        the readings corpus (…/humdes). It holds real people's birth
//                   data and is kept outside the repository. Or WITNESS_CORPUS_DIR.
//   --out           manifest, engine files, runs and the summary go here, outside
//                   the repository. Or WITNESS_GROUP_OUT_DIR.
//   --inputs-dir    engine results per person, `<label>.json`, as the solo loop
//                   writes them. Or WITNESS_BATCH_INPUTS_DIR.
//   --reference-hd  for a person with no engine results, use the Human Design
//                   reference values the corpus itself holds. That is one engine,
//                   not all of them: enough to prove the path, not to judge a reading.
//   --live          call the model. Without it the matrix runner's stub writes
//                   filler, so only the plumbing and the gates are exercised.
//
// Everything written carries labels (subject01, …), never a name.

import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseModeDoc, type SelemeneEngineOutput } from '../src/index.js';
import { LabelMap, optionValue, resolveLabelMapPath } from './lib/loop-env.js';

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), '..');

/** Which mode document a kind of reading uses, and how the relationship is described to it. A one-person kind has no relationship. */
const KIND_PLAN: Record<string, { modeFile: string; relationship?: string; role?: string } | null> = {
  compatibility: { modeFile: 'partner-synastry.md', relationship: 'custom' },
  business: { modeFile: 'business-partners.md', relationship: 'business-partners' },
  // The corpus does not say who is parent and who is child, so no family role is assigned.
  family: { modeFile: 'family-penta.md', relationship: 'family', role: 'member' },
  hologenetic: { modeFile: 'hologenetic-profile.md' },
};

interface GroupReading { id: string; kind: string; people: Array<{ label: string; reference: any }> }
interface Skipped { id: string; kind: string; people: number; reason: string }

function readJson(path: string): any {
  return JSON.parse(readFileSync(path, 'utf8'));
}

function listDirs(path: string): string[] {
  return readdirSync(path, { withFileTypes: true }).filter((d) => d.isDirectory()).map((d) => d.name).sort();
}

/** Every reading of a group kind, with people as labels. Folder names never leave this function. */
function loadGroupReadings(corpusDir: string, labels: LabelMap): GroupReading[] {
  const readings: GroupReading[] = [];
  const root = join(corpusDir, 'readings');
  for (const kind of listDirs(root)) {
    if (!(kind in KIND_PLAN)) continue;
    listDirs(join(root, kind)).forEach((folder, index) => {
      const dir = join(root, kind, folder);
      const inputs = readdirSync(dir).filter((f) => f.endsWith('_input.json')).sort();
      const people = inputs.map((file) => {
        const name = String(readJson(join(dir, file)).birth_data?.name ?? '');
        const expectedPath = join(dir, file.replace('_input.json', '_expected.json'));
        return {
          label: labels.labelFor(name),
          reference: existsSync(expectedPath) ? readJson(expectedPath).expected : undefined,
        };
      });
      readings.push({ id: `${kind}-${String(index + 1).padStart(2, '0')}`, kind, people });
    });
  }
  return readings;
}

/** The corpus's own Human Design reference values, shaped as one engine result. Not an engine calculation. */
function referenceHumanDesign(expected: any): SelemeneEngineOutput | undefined {
  if (!expected || typeof expected.type !== 'string') return undefined;
  const gate = (key: string) => (typeof expected[key]?.gate === 'number' ? { gate: expected[key].gate } : undefined);
  const side = (prefix: string) => {
    const out: Record<string, { gate: number }> = {};
    for (const body of ['sun', 'earth']) {
      const g = gate(`${prefix}_${body}`);
      if (g) out[body] = g;
    }
    return out;
  };
  return {
    engine_id: 'human-design',
    result: {
      hd_type: expected.type,
      profile: expected.profile?.text,
      authority: expected.authority,
      incarnation_cross: expected.incarnation_cross?.name,
      personality_activations: side('personality'),
      design_activations: side('design'),
    },
    witness_prompt: '',
    consciousness_level: 0,
    metadata: {
      calculation_time_ms: 0,
      backend: 'humdes-corpus-reference',
      precision_achieved: 'reference',
      cached: true,
      timestamp: new Date().toISOString(),
      engine_version: 'reference',
    },
    envelope_version: '1',
  };
}

function main(): void {
  process.umask(0o077);
  const corpusDir = optionValue('corpus', 'WITNESS_CORPUS_DIR');
  const outDir = optionValue('out', 'WITNESS_GROUP_OUT_DIR');
  if (!corpusDir || !outDir) {
    console.error('Usage: tsx scripts/group-research-loop.ts --corpus=<dir> --out=<dir> [--inputs-dir=<dir>] [--reference-hd] [--live] [--patterns=<file.jsonl>] [--label-map=<file>]');
    process.exit(1);
  }
  const inputsDir = optionValue('inputs-dir', 'WITNESS_BATCH_INPUTS_DIR');
  const referenceHd = process.argv.includes('--reference-hd');
  const live = process.argv.includes('--live');
  const patterns = optionValue('patterns', undefined);

  const labels = LabelMap.load(resolveLabelMapPath());
  const readings = loadGroupReadings(resolve(corpusDir), labels);
  labels.save();

  const out = resolve(outDir);
  const enginesDir = join(out, 'engines');
  const runsDir = join(out, 'runs');
  mkdirSync(enginesDir, { recursive: true });
  mkdirSync(runsDir, { recursive: true });

  const facts = { from_inputs: new Set<string>(), reference_hd: new Set<string>(), missing: new Set<string>() };
  const engineFor = (person: GroupReading['people'][number]): SelemeneEngineOutput[] | undefined => {
    const inputFile = inputsDir ? join(resolve(inputsDir), `${person.label}.json`) : undefined;
    if (inputFile && existsSync(inputFile)) {
      const engines = (readJson(inputFile).engines ?? []).filter((e: any) => !e._error);
      if (engines.length) {
        facts.from_inputs.add(person.label);
        return engines;
      }
    }
    const reference = referenceHd ? referenceHumanDesign(person.reference) : undefined;
    if (reference) {
      facts.reference_hd.add(person.label);
      return [reference];
    }
    facts.missing.add(person.label);
    return undefined;
  };

  const runs: any[] = [];
  const skipped: Skipped[] = [];
  for (const reading of readings) {
    const skip = (reason: string) => skipped.push({ id: reading.id, kind: reading.kind, people: reading.people.length, reason });
    const plan = KIND_PLAN[reading.kind];
    if (!plan) {
      skip(`no mode document for ${reading.kind} readings`);
      continue;
    }
    const mode = parseModeDoc(join(PACKAGE_DIR, 'modes', plan.modeFile));
    const { min, max } = mode.frontmatter.subject_count;
    if (reading.people.length < min || reading.people.length > max) {
      const takes = min === max ? `exactly ${min}` : `${min} to ${max}`;
      skip(`${plan.modeFile} takes ${takes} people; this reading has ${reading.people.length}`);
      continue;
    }
    const engines = reading.people.map(engineFor);
    if (engines.some((e) => !e)) {
      skip(`no engine results for ${engines.filter((e) => !e).length} of ${reading.people.length} people`);
      continue;
    }
    reading.people.forEach((p, i) => writeFileSync(join(enginesDir, `${p.label}.prod.json`), JSON.stringify(engines[i], null, 2)));
    runs.push({
      id: reading.id,
      mode_file: plan.modeFile,
      consciousness_level: 3,
      language: 'en',
      subjects: reading.people.map((p, i) => ({
        slug: p.label,
        role: plan.role ?? mode.frontmatter.roles[i] ?? mode.frontmatter.roles.at(-1) ?? 'member',
        name: p.label,
      })),
      relationship_context: plan.relationship
        ? {
            type: plan.relationship,
            mapping_goal: 'Witness deterministic structural and energetic resonance between the fields.',
            sensitivity_level: 'medium',
          }
        : null,
      jev: 'off',
      source_pack: false,
    });
  }

  const manifestPath = join(out, 'manifest.json');
  writeFileSync(manifestPath, JSON.stringify({ engines_dir: enginesDir, runs }, null, 2));

  let rows: any[] = [];
  let runnerExit: number | null = null;
  if (runs.length) {
    const args = ['exec', 'tsx', 'scripts/mode-matrix-runner.ts', manifestPath, runsDir];
    if (!live) args.push('--stub');
    if (patterns) args.push(`--patterns=${resolve(patterns)}`);
    const child = spawnSync('pnpm', args, { cwd: PACKAGE_DIR, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    runnerExit = child.status;
    const summaryPath = join(runsDir, 'matrix-summary.json');
    if (existsSync(summaryPath)) rows = readJson(summaryPath);
    if (child.status !== 0 && !rows.length) console.error((child.stderr || '').slice(-600));
  }

  const kinds = Object.keys(KIND_PLAN);
  const byKind = Object.fromEntries(kinds.map((kind) => {
    const kindRows = rows.filter((r) => String(r.id).startsWith(`${kind}-`));
    const ok = kindRows.filter((r) => r.status === 'ok');
    const sum = (pick: (r: any) => number) => ok.reduce((t, r) => t + (pick(r) || 0), 0);
    return [kind, {
      readings: readings.filter((r) => r.kind === kind).length,
      skipped: skipped.filter((s) => s.kind === kind).length,
      run: kindRows.length,
      completed: ok.length,
      errors: kindRows.length - ok.length,
      verification_pass: ok.filter((r) => r.verification === 'PASS').length,
      passes: sum((r) => r.passes),
      gate_passes: {
        word_fit: sum((r) => r.rubric?.word_fit),
        facts: sum((r) => r.rubric?.facts),
        layers: sum((r) => r.rubric?.layers),
        guard: sum((r) => r.rubric?.guard),
      },
      patterns: {
        extracted: sum((r) => r.patterns?.extracted),
        stored: sum((r) => r.patterns?.stored),
        retrieved: sum((r) => r.patterns?.retrieved),
      },
    }];
  }));

  const summary = {
    generated: new Date().toISOString(),
    llm_mode: live ? 'live' : 'stub',
    engine_facts: {
      people_with_engine_results: facts.from_inputs.size,
      people_on_reference_human_design_only: facts.reference_hd.size,
      people_without_any: facts.missing.size,
    },
    readings: { total: readings.length, run: runs.length, skipped: skipped.length },
    runner_exit: runnerExit,
    by_kind: byKind,
    skipped,
    runs: rows.map((r) => ({ id: r.id, mode: r.mode, subjects: r.subjects, status: r.status, passes: r.passes, verification: r.verification, rubric: r.rubric, patterns: r.patterns, error: r.error })),
  };
  writeFileSync(join(out, 'group-summary.json'), JSON.stringify(summary, null, 2));

  const md = [
    '# Group research loop',
    '',
    `Generated: ${summary.generated}`,
    `LLM mode: ${live ? 'live' : 'stub (prose is filler; only the plumbing and the gates are exercised)'}`,
    `Engine facts: ${facts.from_inputs.size} people with engine results, ${facts.reference_hd.size} on Human Design reference values only, ${facts.missing.size} without any`,
    `Readings: ${readings.length} | Run: ${runs.length} | Skipped: ${skipped.length}`,
    '',
    '| Kind | Readings | Run | Completed | Verification pass | Passes | Word fit | Facts | Layers | Guard | Skipped |',
    '|------|----------|-----|-----------|-------------------|--------|----------|-------|--------|-------|---------|',
    ...kinds.map((kind) => {
      const k = byKind[kind];
      return `| ${kind} | ${k.readings} | ${k.run} | ${k.completed} | ${k.verification_pass} | ${k.passes} | ${k.gate_passes.word_fit} | ${k.gate_passes.facts} | ${k.gate_passes.layers} | ${k.gate_passes.guard} | ${k.skipped} |`;
    }),
    '',
    '## Skipped',
    ...(skipped.length ? skipped.map((s) => `- ${s.id}: ${s.reason}`) : ['- none']),
    '',
  ];
  writeFileSync(join(out, 'group-summary.md'), md.join('\n'));

  console.log(JSON.stringify({ readings: summary.readings, engine_facts: summary.engine_facts, runner_exit: runnerExit, by_kind: byKind }, null, 2));
  console.log(`Summary saved to ${out}/group-summary.md`);
}

main();
