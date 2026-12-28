// Where the research loops read and write, and how people are named in what they write.
//
// Two rules:
// - No path below has a default that points at a particular machine. The loop
//   refuses to start until each directory is given by option or environment.
// - A person is written as a label (subject01, subject02, …). The map from
//   names to labels lives outside the repository and is never committed.

import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const PACKAGE_DIR = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');

export const DEFAULT_LABEL_MAP_PATH = join(homedir(), '.config', 'selemene', 'label-map.json');
export const DEFAULT_BATCH_CONFIG_PATH = '/tmp/humdes-batch-config.json';

/** Read `--name=value` from argv, else the environment variable, else undefined. */
export function optionValue(
  name: string,
  envName: string | undefined,
  argv: string[] = process.argv,
  env: NodeJS.ProcessEnv = process.env,
): string | undefined {
  const prefix = `--${name}=`;
  const arg = argv.find((a) => a.startsWith(prefix));
  if (arg) return arg.slice(prefix.length);
  const fromEnv = envName ? env[envName] : undefined;
  return fromEnv && fromEnv.trim() ? fromEnv : undefined;
}

export interface LoopPaths {
  /** Engine results per person: `<label>.json`, `{ birth_data, engines }`. */
  inputsDir: string;
  /** One folder per person, named by label; the solo runner writes here. */
  solosDir: string;
  /** Batch results and batch lessons. */
  researchDir: string;
  /** Batch config: `{ batches: Person[][] }`. */
  configPath: string;
  /** Directory the solo runner is started in. Defaults to this package. */
  runnerWorkdir: string;
  labelMapPath: string;
}

export function resolveLoopPaths(
  argv: string[] = process.argv,
  env: NodeJS.ProcessEnv = process.env,
): LoopPaths {
  const inputsDir = optionValue('inputs-dir', 'WITNESS_BATCH_INPUTS_DIR', argv, env);
  const solosDir = optionValue('solos-dir', 'WITNESS_SOLOS_DIR', argv, env);
  const researchDir = optionValue('research-dir', 'WITNESS_RESEARCH_DIR', argv, env);
  const missing = [
    !inputsDir && '--inputs-dir or WITNESS_BATCH_INPUTS_DIR',
    !solosDir && '--solos-dir or WITNESS_SOLOS_DIR',
    !researchDir && '--research-dir or WITNESS_RESEARCH_DIR',
  ].filter(Boolean);
  if (missing.length) {
    throw new Error(
      `The research loop needs its directories and has no default for them. Missing: ${missing.join('; ')}. ` +
        'Keep them outside the repository: they hold real people\'s readings.',
    );
  }
  return {
    inputsDir: resolve(inputsDir!),
    solosDir: resolve(solosDir!),
    researchDir: resolve(researchDir!),
    configPath: resolve(optionValue('config', 'WITNESS_BATCH_CONFIG', argv, env) ?? DEFAULT_BATCH_CONFIG_PATH),
    runnerWorkdir: resolve(optionValue('runner-workdir', 'WITNESS_RUNNER_WORKDIR', argv, env) ?? PACKAGE_DIR),
    labelMapPath: resolveLabelMapPath(argv, env),
  };
}

export function resolveLabelMapPath(
  argv: string[] = process.argv,
  env: NodeJS.ProcessEnv = process.env,
): string {
  return resolve(optionValue('label-map', 'WITNESS_LABEL_MAP', argv, env) ?? DEFAULT_LABEL_MAP_PATH);
}

export function normaliseName(name: string): string {
  return name.trim().toLowerCase().replace(/\s+/g, ' ');
}

function labelNumber(label: string): number {
  const m = /^subject(\d+)$/.exec(label);
  return m ? Number(m[1]) : 0;
}

/** Names to labels. A name seen for the first time gets the next free number. */
export class LabelMap {
  private readonly labels: Record<string, string>;
  private dirty = false;

  constructor(readonly path: string, labels: Record<string, string> = {}) {
    this.labels = { ...labels };
  }

  static load(path: string = resolveLabelMapPath()): LabelMap {
    if (!existsSync(path)) return new LabelMap(path);
    const parsed = JSON.parse(readFileSync(path, 'utf8')) as { labels?: Record<string, string> };
    return new LabelMap(path, parsed.labels ?? {});
  }

  get size(): number {
    return Object.keys(this.labels).length;
  }

  labelFor(name: string): string {
    const key = normaliseName(name);
    if (!key) throw new Error('A person needs a name before they can be given a label.');
    const known = this.labels[key];
    if (known) return known;
    const next = Math.max(0, ...Object.values(this.labels).map(labelNumber)) + 1;
    const label = `subject${String(next).padStart(2, '0')}`;
    this.labels[key] = label;
    this.dirty = true;
    return label;
  }

  /** Write the map back when it gained a label. Owner-only file. */
  save(): void {
    if (!this.dirty) return;
    mkdirSync(dirname(this.path), { recursive: true, mode: 0o700 });
    writeFileSync(this.path, `${JSON.stringify({ version: 1, labels: this.labels }, null, 2)}\n`, { mode: 0o600 });
    this.dirty = false;
  }
}

function slugOf(name: string): string {
  return name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
}

/**
 * Replace each person's name with their label, so every later step (folder
 * names, request files, results, lessons, console lines) carries the label.
 * `legacySlug` is the folder name earlier runs used. It is kept in memory only
 * (not enumerable, so it is never serialised), to find engine results that were
 * fetched before labels existed.
 */
export function labelBatch<T extends { name: string }>(
  people: T[],
  labels: LabelMap,
): Array<T & { legacySlug: string }> {
  return people.map((person) => {
    const labelled = { ...person, name: labels.labelFor(person.name) } as T & { legacySlug: string };
    Object.defineProperty(labelled, 'legacySlug', { value: slugOf(person.name), enumerable: false });
    return labelled;
  });
}
