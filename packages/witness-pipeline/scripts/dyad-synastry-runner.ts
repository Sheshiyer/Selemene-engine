/**
 * Dyad / Partner Synastry Runner
 *
 * Drives `modes/partner-synastry.md` for two subjects using deterministic engine
 * results plus optional `noesis.vedic-lineage.v1` anchors. Emits zero raw birth
 * data and verifies every pass through `runFinalVerification`.
 *
 * Usage:
 *   tsx scripts/dyad-synastry-runner.ts <input.json> <output-dir> [--live]
 */
import { promises as fs } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import {
  IntegratedReadingOrchestrator,
  parseModeDoc,
  createSourcePack,
  runFinalVerification,
  type FinalVerificationResult,
  type JevPassGate,
  type LlmCall,
  type PassResult,
  type RegisterBand,
  type ReportLevel,
  type SelemeneEngineOutput,
  type SourcePack,
  buildEngineFactsBlock,
} from '../src/index.js';
import { FilePatternStore } from '../src/patterns/file-store.js';
import { createLlmCall } from './lib/multi-llm.js';

const SCRIPT_DIR = dirname(fileURLToPath(import.meta.url));
const DEFAULT_MODE_PATH = resolve(SCRIPT_DIR, '../modes/partner-synastry.md');

export interface DyadSubjectSpec {
  id?: string;
  name: string;
  role?: string;
  label?: string;
  engineResults: SelemeneEngineOutput[];
}

export interface DyadSynastryRunInput {
  pairId: string;
  subjects: [DyadSubjectSpec, DyadSubjectSpec];
  relationshipContext?: {
    type: string;
    mapping_goal: string;
    sensitivity_level: 'low' | 'medium' | 'high';
  };
  consciousnessLevel?: number;
  language?: string;
  /** Optional shared `vedic-lineage` bundle or per-subject supplement. */
  vedicLineageOutput?: SelemeneEngineOutput;
  /** Path to mode document. Defaults to `modes/partner-synastry.md`. */
  modePath?: string;
  /** Optional output directory; when provided, writes reading.md, dyad-result.json, and source-pack/. */
  outputDir?: string;
  /** Custom LLM call; overrides `--live` / stub selection when supplied. */
  llm?: LlmCall;
  /** Use live OmniRoute/multi-llm gateway when true and `llm` is not provided. */
  live?: boolean;
  /** Optional Jev pass gate. */
  jevGate?: JevPassGate;
  /** Optional Jev retry budget. */
  jevRetry?: { maxRetries: number };
  /** Optional pattern memory: a JSON Lines file read before the run and written after it. */
  patternsFile?: string;
}

export interface DyadSynastryRunResult {
  pairId: string;
  mode: string;
  reportLevel: ReportLevel;
  subjectNames: [string, string];
  register: RegisterBand;
  relationshipHeader?: string;
  passes: PassResult[];
  assembled: string;
  verification: FinalVerificationResult;
  sourcePack?: SourcePack;
}

const ZODIAC_SIGNS = [
  'Aries', 'Taurus', 'Gemini', 'Cancer', 'Leo', 'Virgo',
  'Libra', 'Scorpio', 'Sagittarius', 'Capricorn', 'Aquarius', 'Pisces',
] as const;

function readSignName(v: unknown): string | undefined {
  if (typeof v === 'number' && Number.isInteger(v) && v >= 0 && v <= 11) return ZODIAC_SIGNS[v];
  if (typeof v === 'string' && v.trim()) return v.trim();
  if (v && typeof v === 'object') {
    const obj = v as Record<string, unknown>;
    if (obj.jaimini && typeof obj.jaimini === 'object') return readSignName((obj.jaimini as Record<string, unknown>).sign);
    return readSignName(obj.sign ?? obj.sign_index);
  }
  return undefined;
}

function readPlanetName(v: unknown): string | undefined {
  if (typeof v === 'string' && v.trim()) return v.trim();
  if (v && typeof v === 'object') {
    const obj = v as Record<string, unknown>;
    const p = obj.body ?? obj.planet;
    if (typeof p === 'string' && p.trim()) return p.trim();
  }
  return undefined;
}

function summariseSubjectForStub(name: string, engines: SelemeneEngineOutput[]): string {
  const parts: string[] = [];
  for (const engine of engines) {
    const r = (engine.result && typeof engine.result === 'object' ? engine.result : {}) as Record<string, unknown>;
    const payloads = Array.isArray(r.profiles)
      ? [r, ...r.profiles.filter((p): p is Record<string, unknown> => Boolean(p && typeof p === 'object'))]
      : [r];
    for (const p of payloads) {
      const lagna = readSignName(p.lagna_sign) ?? readSignName(p.lagna);
      if (lagna) parts.push(`${name} has ${lagna} Lagna`);
      const ck7 = (p.karakas_default_7 ?? p.chara_karakas_7 ?? p.chara_karakas) as Record<string, unknown> | undefined;
      const roles7 = (ck7?.roles ?? {}) as Record<string, unknown>;
      const ak = readPlanetName(roles7.AK ?? ck7?.ak ?? p.atmakaraka);
      const dk = readPlanetName(roles7.DK ?? ck7?.dk ?? p.darakaraka);
      if (ak) parts.push(`${name} Atmakaraka is ${ak}`);
      if (dk) parts.push(`${name} Darakaraka is ${dk}`);
      const arudhas = (p.arudhas_parashara_jaimini ?? p.arudhas) as Record<string, unknown> | undefined;
      if (arudhas) {
        for (const k of ['AL', 'A7', 'UL', 'A4']) {
          const s = readSignName(arudhas[k] ?? arudhas[k.toLowerCase()]);
          if (s) parts.push(`${name} ${k} stands in ${s}`);
        }
      }
      if (typeof p.nakshatra_name === 'string') parts.push(`${name} Moon nakshatra is ${p.nakshatra_name}`);
      if (typeof p.tithi_name === 'string') parts.push(`${name} tithi is ${p.tithi_name}`);
      const cp = (p.current_period ?? p.dasha_snapshot) as Record<string, unknown> | undefined;
      const md = readPlanetName(cp?.mahadasha ?? p.mahadasha);
      const ad = readPlanetName(cp?.antardasha ?? p.antardasha);
      const pd = readPlanetName(cp?.pratyantardasha ?? p.pratyantardasha);
      if (md) parts.push(`${name} Vimshottari mahadasha is ${md}`);
      if (ad) parts.push(`${name} antardasha is ${ad}`);
      if (pd) parts.push(`${name} pratyantardasha is ${pd}`);
      if (typeof p.hd_type === 'string') parts.push(`${name} Human Design type is ${p.hd_type}`);
      if (typeof p.profile === 'string') parts.push(`${name} profile is ${p.profile}`);
      if (typeof p.authority === 'string') parts.push(`${name} authority is ${p.authority}`);
      if (Array.isArray(p.active_channels) && p.active_channels.length) {
        parts.push(`${name} active channel ${p.active_channels.join(', ')}`);
      }
      const gates = new Set<number>();
      if (Array.isArray(p.gates)) {
        for (const g of p.gates) if (typeof g === 'number') gates.add(g);
      }
      for (const actKey of ['personality_activations', 'design_activations'] as const) {
        const acts = p[actKey];
        if (acts && typeof acts === 'object') {
          for (const v of Object.values(acts as Record<string, unknown>)) {
            const g = (v as Record<string, unknown> | null)?.gate;
            if (typeof g === 'number') gates.add(g);
          }
        }
      }
      if (gates.size) parts.push(`${name} active gates ${[...gates].sort((a, b) => a - b).join(', ')}`);
    }
  }
  return parts.length ? `${parts.join('. ')}.` : `${name} presents a grounded descriptive field.`;
}

export function createDyadStubLlm(
  subjectNames: [string, string],
  engineResultsBySubject: [SelemeneEngineOutput[], SelemeneEngineOutput[]],
): LlmCall {
  const factSentences = [
    summariseSubjectForStub(subjectNames[0], engineResultsBySubject[0]),
    summariseSubjectForStub(subjectNames[1], engineResultsBySubject[1]),
  ].join(' ');
  const framingSentence =
    'Deterministic partner anchors govern this descriptive reading across Vedic Jyotish, Vimshottari dasha, Human Design, Gene Keys Life\'s Work, and Panchanga transit layers. ' +
    'Nothing here claims you are soulmates or predicts marriage, divorce, lifespan, or medical diagnosis. ' +
    'One open question invites mutual reflection on how both fields meet today.';

  return async (_system: string, user: string) => {
    const targetMatch = user.match(/Target ~(\d+) words/);
    const targetWords = targetMatch ? Number(targetMatch[1]) : 400;
    const base = `${factSentences} ${framingSentence}`;
    const chunks: string[] = [base];
    while (chunks.join(' ').split(/\s+/).filter(Boolean).length < targetWords) {
      chunks.push(framingSentence);
    }
    const words = chunks.join(' ').split(/\s+/).filter(Boolean);
    const trimmed = words.slice(0, Math.max(targetWords, factSentences.split(/\s+/).length + 25)).join(' ');
    return /[.!?]$/.test(trimmed) ? trimmed : `${trimmed}.`;
  };
}

function attachLineageOutput(
  subjects: [DyadSubjectSpec, DyadSubjectSpec],
  vedicLineageOutput?: SelemeneEngineOutput,
): [SelemeneEngineOutput[], SelemeneEngineOutput[]] {
  const baseA = [...subjects[0].engineResults];
  const baseB = [...subjects[1].engineResults];
  if (!vedicLineageOutput) return [baseA, baseB];

  const r = vedicLineageOutput.result as Record<string, unknown> | undefined;
  const profiles = Array.isArray(r?.profiles) ? (r!.profiles as Array<Record<string, unknown>>) : null;
  if (profiles && profiles.length >= 2) {
    const idA = subjects[0].id;
    const idB = subjects[1].id;
    const profA = (idA ? profiles.find((p) => p.id === idA) : undefined) ?? profiles[0];
    const profB = (idB ? profiles.find((p) => p.id === idB) : undefined) ?? profiles[1];
    const sharedPairMeta = {
      schema: r?.schema,
      kala_chakra_synastry: r?.kala_chakra_synastry,
      cross_chart_arudhas: r?.cross_chart_arudhas,
      dig_vs_kala_chakra: r?.dig_vs_kala_chakra,
      longevity_selector: r?.longevity_selector,
    };
    baseA.push({ ...vedicLineageOutput, result: { ...profA, ...sharedPairMeta } });
    baseB.push({ ...vedicLineageOutput, result: { ...profB, ...sharedPairMeta } });
    return [baseA, baseB];
  }

  baseA.push(vedicLineageOutput);
  baseB.push(vedicLineageOutput);
  return [baseA, baseB];
}

export async function runDyadSynastry(input: DyadSynastryRunInput): Promise<DyadSynastryRunResult> {
  const consciousnessLevel = Math.max(2, input.consciousnessLevel ?? 3);
  const mode = parseModeDoc(input.modePath ?? DEFAULT_MODE_PATH);
  const subjectNames: [string, string] = [input.subjects[0].name, input.subjects[1].name];
  const subjectRoles = input.subjects.map((s) => ({
    role: s.role ?? 'partner',
    name: s.name,
    ...(s.label ? { label: s.label } : {}),
  }));
  const relationshipContext = input.relationshipContext ?? {
    type: 'unmarried-partners',
    mapping_goal: 'Witness deterministic structural and energetic resonance between both fields.',
    sensitivity_level: 'medium' as const,
  };

  const patternStore = input.patternsFile
    ? new FilePatternStore(input.patternsFile, { run: input.pairId, excludeRun: input.pairId })
    : undefined;
  const engineResultsBySubject = attachLineageOutput(input.subjects, input.vedicLineageOutput);
  const llm = input.llm
    ?? (input.live
      ? createLlmCall({ temperature: 0.7, timeout_ms: 180_000 })
      : createDyadStubLlm(subjectNames, engineResultsBySubject));

  const orchestrator = new IntegratedReadingOrchestrator({
    mode,
    llm,
    jevGate: input.jevGate,
    jevRetry: input.jevRetry,
  });

  const out = await orchestrator.run({
    subjectNames,
    subjectRoles,
    relationshipContext,
    engineResultsBySubject,
    consciousnessLevel,
    language: input.language,
    ...(patternStore
      ? {
          retriever: patternStore,
          retrievalQuery: buildEngineFactsBlock({ subjectNames, subjectRoles, engineResultsBySubject }),
          retrievalFilters: { mode: mode.frontmatter.mode },
        }
      : {}),
  });

  const verification = runFinalVerification({ passes: out.passes });
  const reportLevel: ReportLevel = mode.frontmatter.report_level ?? 'L2';

  let sourcePack: SourcePack | undefined;
  if (input.outputDir) {
    await fs.mkdir(input.outputDir, { recursive: true });
    const sourcePackDir = join(input.outputDir, 'source-pack');
    sourcePack = await createSourcePack({
      personId: input.pairId,
      readingMarkdown: out.assembled,
      engineResults: engineResultsBySubject.flat(),
      outputDir: sourcePackDir,
      reportLevel,
      language: input.language,
    });
    await fs.writeFile(join(input.outputDir, 'reading.md'), out.assembled, 'utf8');
    await fs.writeFile(
      join(input.outputDir, 'dyad-result.json'),
      JSON.stringify(
        {
          pair_id: input.pairId,
          mode: out.mode,
          report_level: reportLevel,
          subject_names: subjectNames,
          register: out.register,
          verification,
          passes: out.passes.map((p) => ({ id: p.id, title: p.title, rubric: p.rubric, jev: p.jev })),
        },
        null,
        2,
      ),
      'utf8',
    );
  }

  if (patternStore) await patternStore.upsertPatterns(out.patterns);

  return {
    pairId: input.pairId,
    mode: out.mode,
    reportLevel,
    subjectNames,
    register: out.register,
    relationshipHeader: out.relationship_header,
    passes: out.passes,
    assembled: out.assembled,
    verification,
    sourcePack,
  };
}

async function main(): Promise<void> {
  const [inputJsonPath, outDir] = process.argv.slice(2).filter((a) => !a.startsWith('--'));
  const live = process.argv.includes('--live');
  const patternsArg = process.argv.find((a) => a.startsWith('--patterns='));
  const patternsFile = patternsArg ? resolve(patternsArg.slice('--patterns='.length)) : undefined;
  if (!inputJsonPath || !outDir) {
    console.error('Usage: tsx scripts/dyad-synastry-runner.ts <input.json> <output-dir> [--live]');
    process.exit(1);
  }
  const raw = JSON.parse(await fs.readFile(inputJsonPath, 'utf8')) as DyadSynastryRunInput;
  const result = await runDyadSynastry({ ...raw, outputDir: outDir, live, ...(patternsFile ? { patternsFile } : {}) });
  console.log(JSON.stringify({
    pairId: result.pairId,
    mode: result.mode,
    passes: result.passes.length,
    verification: result.verification,
    sourcePackDir: result.sourcePack?.outputDir,
  }, null, 2));
  if (!result.verification.passed) process.exit(1);
}

const isDirectCli = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isDirectCli) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
