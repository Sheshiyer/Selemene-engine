import type { SectionRubric } from './integrated.js';
import { leakageGate, blockViolations } from './leakage-gate.js';

/** Count report text and numbers, excluding Markdown-only separators and punctuation. */
export function countReportWords(text: string): number {
  return text.trim().split(/\s+/).filter((token) => /[\p{L}\p{N}]/u.test(token)).length;
}

export interface AuditSectionInput {
  sectionId: string;
  title: string;
  targetWords: number;
  output: string;
  modelRequested: string;
  modelUsed: string;
  latencyMs: number;
  engineResults?: any[];
  relationshipType?: string;
  /**
   * Optional public reader-facing content. When supplied, the deterministic
   * leakage gate runs against this text and its pass/fail result plus the
   * compact block-violation list are attached to the SectionRubric.
   */
  publicContent?: string;
}

const SYSTEM_PATTERNS = [
  /\b(Vedic|Lagna|house|planet|nakshatra|pada|dasha|antardasha|Sade Sati)\b/gi,
  /\b(Human Design|HD|gate|channel|profile|authority|type|center)\b/gi,
  /\b(Gene Keys|Life's Work|Evolution|Vocation|Pearl|Radiance|Purpose)\b/gi,
  /\b(transit|panchanga|tithi|yoga|karana)\b/gi,
  /\b(Vimshottari|mahadasha|pratyantardasha)\b/gi,
];

const LAYERS: Array<[string, RegExp]> = [
  ['vedic', /\b(Vedic|Lagna|nakshatra|house|planet|Rahu|Ketu)\b/i],
  ['vimshottari', /\b(Vimshottari|mahadasha|antardasha|dasha)\b/i],
  ['human-design', /\b(Human Design|HD|gate|channel|profile|authority|center)\b/i],
  ['gene-keys', /\b(Gene Keys|Life's Work|Evolution|Vocation|Pearl|Radiance|Purpose)\b/i],
  ['transits', /\b(transit|Sade Sati|Saturn|Jupiter)\b/i],
  ['panchanga', /\b(panchanga|tithi|karana|yoga)\b/i],
];

const GUARDRAILS: Record<string, RegExp[]> = {
  wealth: [/guarantee/i, /investment advice/i, /will become rich/i, /definitely inherit/i],
  'love-marriage': [/will marry/i, /inevitable/i, /must divorce/i, /spouse will be/i],
  health: [/diagnos/i, /treatment/i, /cure/i, /will develop/i, /you have .*disease/i],
  'family-lineage': [/will have children/i, /infertile/i, /parent will die/i, /child will/i],
};

// Where a clause starts: sentence ends, semicolons, line breaks and contrastive turns.
const CLAUSE_BREAK_RE = /[.!?;:\n]|\b(?:but|however|yet|although|though)\b/gi;
const NEGATION_RE = /\b(?:not|no|nothing|never|none|nor|neither|cannot|without|rather than)\b|n't\b/i;

/**
 * Whether `output` asserts a guardrail phrase rather than ruling it out. The
 * safeguards ask the model to say what a reading cannot tell ("nothing here
 * says you will marry"), so a match negated earlier in its clause is the
 * safeguard working, not a breach.
 */
function assertsGuardrail(re: RegExp, output: string): boolean {
  const global = new RegExp(re.source, 'gi');
  for (const match of output.matchAll(global)) {
    const before = output.slice(0, match.index);
    let clauseStart = 0;
    for (const brk of before.matchAll(CLAUSE_BREAK_RE)) clauseStart = (brk.index ?? 0) + brk[0].length;
    if (!NEGATION_RE.test(before.slice(clauseStart))) return true;
  }
  return false;
}

const SECTION_THRESHOLDS: Record<string, { minFacts: number; minLayers: number }> = {
  opening: { minFacts: 1, minLayers: 2 },
  'convergence-map': { minFacts: 6, minLayers: 4 },
  'vedic-foundation': { minFacts: 12, minLayers: 1 },
  'karmic-architecture': { minFacts: 6, minLayers: 3 },
  'career-dharma': { minFacts: 6, minLayers: 3 },
  wealth: { minFacts: 5, minLayers: 3 },
  'love-marriage': { minFacts: 5, minLayers: 3 },
  health: { minFacts: 4, minLayers: 2 },
  'family-lineage': { minFacts: 4, minLayers: 2 },
  'master-timeline': { minFacts: 8, minLayers: 3 },
  'remedies-practices': { minFacts: 4, minLayers: 3 },
  'final-synthesis': { minFacts: 5, minLayers: 4 },
};

const DEFAULT_THRESHOLDS = { minFacts: 3, minLayers: 3 };

// Unsubstituted template slots such as `[... from engine results]`.
const PLACEHOLDER_RE = /\[[^\]]*\bfrom engine results\b[^\]]*\]/i;
const MIN_CHART_FIDELITY = 0.5;
const PASS_CHART_FIDELITY = 0.8;

// A rubric from auditSectionOutput always carries a placeholder verdict.
export interface AuditedSectionRubric extends SectionRubric {
  placeholder_gate: 'pass' | 'fail';
}

function extractKeyFactsFromEngines(engines: any[]): Set<string> {
  const facts = new Set<string>();
  for (const e of engines) {
    const r = e.result || {};
    if (r.lagna_sign) facts.add(`lagna:${String(r.lagna_sign).toLowerCase()}`);
    if (r.lagna) facts.add(`lagna:${String(r.lagna).toLowerCase()}`);
    if (Array.isArray(r.gates)) r.gates.forEach((g: any) => facts.add(`gate:${g}`));
    if (Array.isArray(r.channels)) r.channels.forEach((c: any) => facts.add(`channel:${c}`));
    if (r.mahadasha || r.current_mahadasha) facts.add(`dasha:${(r.mahadasha || r.current_mahadasha)}`.toLowerCase());
    if (r.tithi_name) facts.add(`tithi:${r.tithi_name}`.toLowerCase());
    if (r.nakshatra_name) facts.add(`nakshatra:${r.nakshatra_name}`.toLowerCase());
  }
  return facts;
}

function computeFidelity(output: string, engineFacts: Set<string>): { score: number; details: string[] } {
  if (engineFacts.size === 0) return { score: 0, details: ['no engine facts provided'] };
  const lower = output.toLowerCase();
  let hits = 0;
  const details: string[] = [];
  for (const f of engineFacts) {
    const token = f.split(':')[1] || f;
    if (lower.includes(token)) { hits++; details.push(`hit:${f}`); }
  }
  return { score: hits / engineFacts.size, details };
}

export function auditSectionOutput(input: AuditSectionInput): AuditedSectionRubric {
  const words = countReportWords(input.output);
  const ratio = input.targetWords > 0 ? words / input.targetWords : 0;
  const deterministicFactCount = SYSTEM_PATTERNS.reduce((sum, re) => {
    return sum + (input.output.match(re)?.length ?? 0);
  }, 0);
  const integratedLayerCount = LAYERS.filter(([, re]) => re.test(input.output)).length;
  const thresholds = SECTION_THRESHOLDS[input.sectionId] ?? DEFAULT_THRESHOLDS;
  const guardrailViolations = (GUARDRAILS[input.sectionId] ?? [])
    .filter((re) => assertsGuardrail(re, input.output))
    .map((re) => re.source);

  const engineFacts = extractKeyFactsFromEngines(input.engineResults || []);
  const fid = computeFidelity(input.output, engineFacts);
  const fidelityGate = fid.score >= PASS_CHART_FIDELITY ? 'pass' : fid.score >= MIN_CHART_FIDELITY ? 'warn' : 'fail';

  const publicText = typeof input.publicContent === 'string' ? input.publicContent : undefined;
  const leakage = publicText !== undefined ? leakageGate(publicText) : undefined;
  const leakageBlocks = leakage ? blockViolations(leakage) : [];

  return {
    section_id: input.sectionId,
    title: input.title,
    target_words: input.targetWords,
    actual_words: words,
    word_count_fit: wordCountGate(ratio),
    word_count_ratio: Number(ratio.toFixed(3)),
    deterministic_fact_count: deterministicFactCount,
    deterministic_fact_gate: thresholdGate(deterministicFactCount, thresholds.minFacts),
    integrated_layer_count: integratedLayerCount,
    integrated_layering_gate: thresholdGate(integratedLayerCount, thresholds.minLayers),
    guardrail_gate: guardrailViolations.length === 0 ? 'pass' : 'fail',
    guardrail_violations: guardrailViolations,
    model_requested: input.modelRequested,
    model_used: input.modelUsed,
    latency_ms: input.latencyMs,
    chart_fidelity_score: engineFacts.size > 0 ? Number(fid.score.toFixed(3)) : undefined,
    chart_fidelity_details: engineFacts.size > 0 ? fid.details : undefined,
    placeholder_gate: PLACEHOLDER_RE.test(input.output) ? 'fail' : 'pass',
    chart_fidelity_gate: engineFacts.size > 0 ? fidelityGate : undefined,
    leakage_gate: leakage ? (leakage.passed ? 'pass' : 'fail') : undefined,
    leakage_violations: leakage ? leakageBlocks.map((v) => `${v.pattern_id}@L${v.line_number}: ${v.matched_text}`) : undefined,
  };
}

function thresholdGate(value: number, min: number): 'pass' | 'warn' | 'fail' {
  if (value >= min) return 'pass';
  if (value > 0 && value >= Math.ceil(min / 2)) return 'warn';
  return 'fail';
}

function wordCountGate(ratio: number): 'pass' | 'warn' | 'fail' {
  if (ratio >= 0.8 && ratio <= 1.25) return 'pass';
  if (ratio >= 0.65 && ratio <= 1.45) return 'warn';
  return 'fail';
}
