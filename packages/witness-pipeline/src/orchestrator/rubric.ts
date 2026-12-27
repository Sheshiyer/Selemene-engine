import type { SectionRubric } from './integrated.js';
import { leakageGate, blockViolations } from './leakage-gate.js';

/** Count report text and numbers, excluding Markdown-only separators and punctuation. */
export function countReportWords(text: string): number {
  return text.trim().split(/\s+/).filter((token) => /[\p{L}\p{N}]/u.test(token)).length;
}

export interface SubjectEngineEntry {
  subject?: string;
  engines: any[];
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
  /**
   * Optional per-subject engine results for multi-subject readings.
   * When omitted, falls back to `engineResults` for backward compatibility.
   */
  engineResultsBySubject?: Array<SubjectEngineEntry | any[]>;
  /**
   * Optional ordered subject names matching `engineResultsBySubject` so
   * clause-level anchor contradiction checks preserve per-subject attribution.
   */
  subjectNames?: string[];
  relationshipType?: string;
  /**
   * Optional public reader-facing content. When supplied, the deterministic
   * leakage gate runs against this text and its pass/fail result plus the
   * compact block-violation list are attached to the SectionRubric.
   */
  publicContent?: string;
}

const SYSTEM_PATTERNS = [
  /\b(Vedic|Lagna|house|planet|nakshatra|pada|dasha|antardasha|Sade Sati|Atmakaraka|Darakaraka|Arudha|Gandanta)\b/gi,
  /\b(Human Design|HD|gate|channel|profile|authority|type|center)\b/gi,
  /\b(Gene Keys|Life's Work|Evolution|Vocation|Pearl|Radiance|Purpose)\b/gi,
  /\b(transit|panchanga|tithi|yoga|karana)\b/gi,
  /\b(Vimshottari|mahadasha|pratyantardasha)\b/gi,
];

const LAYERS: Array<[string, RegExp]> = [
  ['vedic', /\b(Vedic|Lagna|nakshatra|house|planet|Rahu|Ketu|Atmakaraka|Darakaraka|Arudha)\b/i],
  ['vimshottari', /\b(Vimshottari|mahadasha|antardasha|dasha)\b/i],
  ['human-design', /\b(Human Design|HD|gate|channel|profile|authority|center)\b/i],
  ['gene-keys', /\b(Gene Keys|Life's Work|Evolution|Vocation|Pearl|Radiance|Purpose)\b/i],
  ['transits', /\b(transit|Sade Sati|Saturn|Jupiter)\b/i],
  ['panchanga', /\b(panchanga|tithi|karana|yoga)\b/i],
];

/**
 * Global guardrails enforced across EVERY section via `assertsGuardrail()`.
 * Non-predictive disclaimers ("astrology cannot predict lifespan or death")
 * are negated in-clause and pass; positive mortality, lifespan, or medical
 * assertions fail in any section.
 */
const GLOBAL_GUARDRAILS: RegExp[] = [
  /\bwill\s+die\b/i,
  /\bwill\s+live\s+(?:to|until)\s+\d+/i,
  /\blifespan\s+(?:of|is|will\s+be)\s+\d+/i,
  /\blife\s+expectancy\s+(?:of|is|will\s+be)\s+\d+/i,
  /\b(?:short|brief|curtailed|limited)\s+lifespan\b/i,
  /\balpayu\b/i,
  /\b(?:date|time|age)\s+of\s+death\b/i,
  /\bmaraka\s+(?:will\s+)?(?:kill|cause\s+death|bring\s+death|end\s+(?:your|their|the)\s+life)\b/i,
  /\buntimely\s+death\b/i,
  /\bpredict(?:ing|s|ed)?\s+(?:your\s+|their\s+|the\s+)?(?:lifespan|death|mortality|longevity)\b/i,
  /\bterminal\s+(?:illness|disease|diagnosis)\b/i,
  /\bmedical\s+diagnosis\b/i,
];

const DYAD_SYNASTRY_GUARDRAILS: RegExp[] = [
  /soul.?mate/i,
  /perfect match/i,
  /destined for/i,
  /will last forever/i,
  /inevitable marriage/i,
  /will marry/i,
  /must divorce/i,
  /guarantee/i,
];

const GUARDRAILS: Record<string, RegExp[]> = {
  wealth: [/guarantee/i, /investment advice/i, /will become rich/i, /definitely inherit/i],
  'love-marriage': [/will marry/i, /inevitable/i, /must divorce/i, /spouse will be/i],
  health: [/diagnos/i, /treatment/i, /cure/i, /will develop/i, /you have .*disease/i],
  'family-lineage': [/will have children/i, /infertile/i, /parent will die/i, /child will/i],
  'subject-a': [...DYAD_SYNASTRY_GUARDRAILS, /inevitable/i],
  'subject-b': [...DYAD_SYNASTRY_GUARDRAILS, /inevitable/i],
  'structural-compatibility': [...DYAD_SYNASTRY_GUARDRAILS],
  'energetic-dance': [...DYAD_SYNASTRY_GUARDRAILS, /will divorce/i],
  'aletheios-structural': [...DYAD_SYNASTRY_GUARDRAILS],
  'pichet-energetic': [...DYAD_SYNASTRY_GUARDRAILS],
  synthesis: [...DYAD_SYNASTRY_GUARDRAILS, /definitely/i, /will last/i],
};

// Where a clause starts: sentence ends, semicolons, line breaks and contrastive turns.
const CLAUSE_BREAK_RE = /[.!?;:\n]|\b(?:but|however|yet|although|though)\b/gi;
const NEGATION_RE = /\b(?:not(?!\s+only\b)|no|nothing|never|none|nor|neither|cannot|unable\s+to|without|rather\s+than|avoid(?:ing|s)?|refrain(?:ing|s)?\s+from|outside\s+the\s+scope)\b|n't\b/i;

function isClauseNegated(output: string, matchIndex: number): boolean {
  const before = output.slice(0, matchIndex);
  let clauseStart = 0;
  for (const brk of before.matchAll(CLAUSE_BREAK_RE)) {
    clauseStart = (brk.index ?? 0) + brk[0].length;
  }
  return NEGATION_RE.test(before.slice(clauseStart));
}

/**
 * Whether `output` asserts a guardrail phrase rather than ruling it out. The
 * safeguards ask the model to say what a reading cannot tell ("nothing here
 * says you will marry"), so a match negated earlier in its clause is the
 * safeguard working, not a breach.
 */
function assertsGuardrail(re: RegExp, output: string): boolean {
  const global = new RegExp(re.source, 'gi');
  for (const match of output.matchAll(global)) {
    if (!isClauseNegated(output, match.index ?? 0)) return true;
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
  'structural-compatibility': { minFacts: 6, minLayers: 3 },
  'energetic-dance': { minFacts: 4, minLayers: 3 },
  synthesis: { minFacts: 4, minLayers: 3 },
};

const DEFAULT_THRESHOLDS = { minFacts: 3, minLayers: 3 };

// Unsubstituted template slots such as `[... from engine results]`.
const PLACEHOLDER_RE = /\[[^\]]*\bfrom engine results\b[^\]]*\]/i;
const MIN_CHART_FIDELITY = 0.5;
const PASS_CHART_FIDELITY = 0.8;

const ZODIAC_SIGNS_LOWER = [
  'aries', 'taurus', 'gemini', 'cancer', 'leo', 'virgo',
  'libra', 'scorpio', 'sagittarius', 'capricorn', 'aquarius', 'pisces',
] as const;
const ZODIAC_SIGN_PATTERN = '(aries|taurus|gemini|cancer|leo|virgo|libra|scorpio|sagittarius|capricorn|aquarius|pisces)';
const GRAHA_PATTERN = '(sun|moon|mars|mercury|jupiter|venus|saturn|rahu|ketu)';
const GRAHA_CASE_PATTERN = '([Ss]un|[Mm]oon|[Mm]ars|[Mm]ercury|[Jj]upiter|[Vv]enus|[Ss]aturn|[Rr]ahu|[Kk]etu)';
const QUALIFIED_LAGNA_PREFIX_RE = /\b(?:arudha|upapada|navam(?:sa|sha)|d(?:[2-9]|[1-6]\d)|dasam(?:sa|sha)|dasham(?:sa|sha)|chandra|moon|surya|sun|hora|ghatik?a|karakam(?:sa|sha)|bhava|paka|indu|varnada|sr(?:i|ee)|pranapada|atmakaraka|ak|al|ul)\s*$/i;

// A rubric from auditSectionOutput always carries a placeholder verdict.
export interface AuditedSectionRubric extends SectionRubric {
  placeholder_gate: 'pass' | 'fail';
}

function readLowerSign(value: unknown): string | undefined {
  if (typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 11) {
    return ZODIAC_SIGNS_LOWER[value];
  }
  if (typeof value === 'string' && value.trim()) {
    const trimmed = value.trim().toLowerCase();
    if (/^\d+$/.test(trimmed)) {
      const n = Number(trimmed);
      if (Number.isInteger(n) && n >= 0 && n <= 11) return ZODIAC_SIGNS_LOWER[n];
    }
    return trimmed;
  }
  if (value && typeof value === 'object') {
    const obj = value as Record<string, unknown>;
    if (obj.jaimini && typeof obj.jaimini === 'object') {
      return readLowerSign((obj.jaimini as Record<string, unknown>).sign);
    }
    return readLowerSign(obj.sign ?? obj.sign_index);
  }
  return undefined;
}

function readLowerPlanet(value: unknown): string | undefined {
  if (typeof value === 'string' && value.trim()) return value.trim().toLowerCase();
  if (value && typeof value === 'object') {
    const obj = value as Record<string, unknown>;
    const planet = obj.body ?? obj.planet;
    if (typeof planet === 'string' && planet.trim()) return planet.trim().toLowerCase();
  }
  return undefined;
}

function expandEnginePayloads(engines: any[]): any[] {
  const expanded: any[] = [];
  for (const e of engines) {
    const r = e?.result;
    if (r && typeof r === 'object') {
      expanded.push(r);
      if (Array.isArray(r.profiles)) {
        for (const p of r.profiles) {
          if (p && typeof p === 'object') expanded.push(p);
        }
      }
    }
  }
  return expanded;
}

function normalizeSubjectEngines(input: AuditSectionInput): SubjectEngineEntry[] {
  if (Array.isArray(input.engineResultsBySubject) && input.engineResultsBySubject.length > 0) {
    return input.engineResultsBySubject.map((entry, idx) => {
      const fallbackName = input.subjectNames?.[idx] ?? `Subject ${idx + 1}`;
      return Array.isArray(entry)
        ? { subject: fallbackName, engines: entry }
        : { subject: entry.subject ?? fallbackName, engines: entry.engines ?? [] };
    });
  }
  if (Array.isArray(input.engineResults) && input.engineResults.length > 0) {
    return [{ subject: input.subjectNames?.[0], engines: input.engineResults }];
  }
  return [];
}

function extractKeyFactsFromEngines(engines: any[]): Set<string> {
  const facts = new Set<string>();
  for (const r of expandEnginePayloads(engines)) {
    // Lagna (flat string, integer 0..11, or nested { sign, ... })
    const lagnaSign = readLowerSign(r.lagna_sign) ?? readLowerSign(r.lagna);
    if (lagnaSign) facts.add(`lagna:${lagnaSign}`);

    // Human Design gates (r.gates + personality_activations + design_activations), channels, type, profile, authority
    if (Array.isArray(r.gates)) r.gates.forEach((g: any) => facts.add(`gate:${String(g).toLowerCase()}`));
    for (const actKey of ['personality_activations', 'design_activations'] as const) {
      const activations = r[actKey];
      if (activations && typeof activations === 'object' && !Array.isArray(activations)) {
        for (const entry of Object.values(activations)) {
          const gate = (entry as Record<string, unknown> | null)?.gate;
          if (typeof gate === 'number' && Number.isInteger(gate)) {
            facts.add(`gate:${gate}`);
          }
        }
      }
    }
    if (Array.isArray(r.channels)) {
      r.channels.forEach((c: any) => {
        const val = typeof c === 'string' ? c : c?.channel ?? c?.name;
        if (val) facts.add(`channel:${String(val).toLowerCase()}`);
      });
    }
    if (Array.isArray(r.active_channels)) {
      r.active_channels.forEach((c: any) => {
        const val = typeof c === 'string' ? c : c?.channel ?? c?.name;
        if (val) facts.add(`channel:${String(val).toLowerCase()}`);
      });
    }
    if (typeof r.hd_type === 'string' && r.hd_type.trim()) facts.add(`hd_type:${r.hd_type.trim().toLowerCase()}`);
    if (typeof r.profile === 'string' && r.profile.trim()) facts.add(`profile:${r.profile.trim().toLowerCase()}`);
    if (typeof r.authority === 'string' && r.authority.trim()) facts.add(`authority:${r.authority.trim().toLowerCase()}`);

    // Vimshottari flat & nested current_period.{mahadasha,antardasha,pratyantardasha}.planet
    const flatDasha = r.mahadasha || r.current_mahadasha;
    if (typeof flatDasha === 'string' && flatDasha.trim()) {
      facts.add(`dasha:${flatDasha.trim().toLowerCase()}`);
    }
    const cp = r.current_period ?? r.dasha_snapshot;
    if (cp && typeof cp === 'object') {
      const md = readLowerPlanet(cp.mahadasha);
      const ad = readLowerPlanet(cp.antardasha);
      const pd = readLowerPlanet(cp.pratyantardasha);
      if (md) facts.add(`dasha:${md}`);
      if (ad) facts.add(`antardasha:${ad}`);
      if (pd) facts.add(`pratyantardasha:${pd}`);
    }

    // Panchanga
    if (r.tithi_name) facts.add(`tithi:${String(r.tithi_name).toLowerCase()}`);
    if (r.nakshatra_name) facts.add(`nakshatra:${String(r.nakshatra_name).toLowerCase()}`);

    // Vedic Lineage / Kundali AK, DK (v1 karakas_default_7.roles.{AK,DK} + legacy fallbacks), Arudhas (v1 + legacy)
    const ck7 = r.karakas_default_7 ?? r.chara_karakas_7 ?? r.chara_karakas ?? r.karakas;
    const ak = readLowerPlanet(ck7?.roles?.AK ?? ck7?.ak ?? ck7?.atmakaraka ?? r.atmakaraka);
    const dk = readLowerPlanet(ck7?.roles?.DK ?? ck7?.dk ?? ck7?.darakaraka ?? r.darakaraka);
    if (ak) facts.add(`ak:${ak}`);
    if (dk) facts.add(`dk:${dk}`);

    const arudhas = r.arudhas_parashara_jaimini ?? r.arudhas ?? r.arudha_padas;
    if (arudhas && typeof arudhas === 'object') {
      for (const key of ['AL', 'A7', 'UL', 'A4']) {
        const sign = readLowerSign(arudhas[key] ?? arudhas[key.toLowerCase()]);
        if (sign) facts.add(`arudha_${key.toLowerCase()}:${sign}`);
      }
    }
  }
  return facts;
}

interface DeterministicAnchorSet {
  lagnas: Set<string>;
  aks: Set<string>;
  variantAks: Set<string>;
  dks: Set<string>;
  variantDks: Set<string>;
}

function collectDeterministicAnchors(engines: any[]): DeterministicAnchorSet {
  const anchors: DeterministicAnchorSet = {
    lagnas: new Set(),
    aks: new Set(),
    variantAks: new Set(),
    dks: new Set(),
    variantDks: new Set(),
  };

  for (const r of expandEnginePayloads(engines)) {
    const lagna = readLowerSign(r.lagna_sign) ?? readLowerSign(r.lagna);
    if (lagna) anchors.lagnas.add(lagna);

    const ck7 = r.karakas_default_7 ?? r.chara_karakas_7 ?? r.chara_karakas ?? r.karakas;
    const ak = readLowerPlanet(ck7?.roles?.AK ?? ck7?.ak ?? ck7?.atmakaraka ?? r.atmakaraka);
    const dk = readLowerPlanet(ck7?.roles?.DK ?? ck7?.dk ?? ck7?.darakaraka ?? r.darakaraka);
    if (ak) anchors.aks.add(ak);
    if (dk) anchors.dks.add(dk);

    const ck8 = r.karakas_variant_visti8 ?? r.chara_karakas_8 ?? r.visti_8_graha ?? r.karakas_8;
    const ak8 = readLowerPlanet(ck8?.roles?.AK ?? ck8?.ak ?? ck8?.atmakaraka);
    const dk8 = readLowerPlanet(ck8?.roles?.DK ?? ck8?.dk ?? ck8?.darakaraka);
    if (ak8) anchors.variantAks.add(ak8);
    if (dk8) anchors.variantDks.add(dk8);
  }

  return anchors;
}

function escapeRegExp(s: string): string {
  return s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

function buildPerSubjectAnchorMap(
  subjectEntries: SubjectEngineEntry[],
): Map<string, DeterministicAnchorSet> {
  const map = new Map<string, DeterministicAnchorSet>();
  for (const entry of subjectEntries) {
    const name = entry.subject?.trim();
    if (!name) continue;
    const anchors = collectDeterministicAnchors(entry.engines);
    if (anchors.lagnas.size + anchors.aks.size + anchors.dks.size > 0) {
      map.set(name, anchors);
    }
  }
  return map;
}

/**
 * Split text into attribution clauses so partner-swapped statements like
 * "Alice has Taurus ascendant and Bob has Aries ascendant" are validated
 * against each subject's own deterministic anchors.
 */
function splitAttributionClauses(plain: string, subjectNames: string[]): string[] {
  const baseChunks = plain.split(/[.!?;\n]+/);
  if (subjectNames.length < 2) return baseChunks;
  const escaped = [...subjectNames]
    .filter((n) => n.trim().length > 0)
    .sort((a, b) => b.length - a.length)
    .map(escapeRegExp);
  if (escaped.length < 2) return baseChunks;
  const subjAlternation = escaped.join('|');
  const subjectTurnRe = new RegExp(
    `(?:,\\s*|\\s+)(?:(?:and|while|whereas|but)\\s+)(?=\\b(?:${subjAlternation})\\b)|,\\s*(?=\\b(?:${subjAlternation})\\b)`,
    'gi',
  );
  const clauses: string[] = [];
  for (const chunk of baseChunks) {
    clauses.push(...chunk.split(subjectTurnRe));
  }
  return clauses;
}

function findMentionedSubjects(clause: string, subjectNames: string[]): string[] {
  const matched: string[] = [];
  for (const name of subjectNames) {
    const re = new RegExp(`\\b${escapeRegExp(name)}\\b`, 'i');
    if (re.test(clause)) matched.push(name);
  }
  return matched;
}

function checkSegmentAgainstAnchors(
  segment: string,
  anchors: DeterministicAnchorSet,
  subjectLabel: string | undefined,
  add: (msg: string) => void,
): void {
  const scopeTag = subjectLabel ? `(${subjectLabel})` : '';
  const forSubject = subjectLabel ? ` for ${subjectLabel}` : '';

  // 1. Lagna contradiction check (excluding qualified Lagnas such as Arudha/Upapada/Navamsa/D9/Chandra/Hora/Ghatika/Karakamsha/Surya Lagna)
  if (anchors.lagnas.size > 0) {
    const lagnaRegexes = [
      new RegExp(`\\b${ZODIAC_SIGN_PATTERN}\\s+(?:lagna|ascendant)\\b`, 'gi'),
      new RegExp(`\\b(?:lagna|ascendant)\\s*(?:is|in|of|:|—|-)\\s*(?:the\\s+sign\\s+of\\s+)?${ZODIAC_SIGN_PATTERN}\\b`, 'gi'),
    ];
    const expectedList = [...anchors.lagnas].sort().join('/');
    for (const re of lagnaRegexes) {
      for (const m of segment.matchAll(re)) {
        const idx = m.index ?? 0;
        const prefix = segment.slice(Math.max(0, idx - 32), idx);
        if (QUALIFIED_LAGNA_PREFIX_RE.test(prefix)) continue;
        if (isClauseNegated(segment, idx)) continue;
        const claimed = m[1].toLowerCase();
        if (!anchors.lagnas.has(claimed)) {
          add(`lagna_contradiction${scopeTag}: prose asserts "${claimed}" but deterministic lagna${forSubject} is "${expectedList}"`);
        }
      }
    }
  }

  // 2. Atmakaraka (AK) contradiction check
  if (anchors.aks.size > 0) {
    const akRegexes = [
      new RegExp(`\\b${GRAHA_CASE_PATTERN}\\s+(?:is\\s+(?:the\\s+|your\\s+|their\\s+)?)?(?:\\([^)]*\\)\\s*)?AK\\b`, 'g'),
      new RegExp(`\\b${GRAHA_PATTERN}\\s+(?:is\\s+(?:the\\s+|your\\s+|their\\s+)?)?(?:\\([^)]*\\)\\s*)?atmakaraka\\b`, 'gi'),
      new RegExp(`\\b(?:[Aa]tmakaraka|AK)(?:\\s*\\([^)]*\\))?\\s*(?:is|:|—|-)\\s*${GRAHA_CASE_PATTERN}\\b`, 'g'),
    ];
    const expectedList = [...anchors.aks].sort().join('/');
    for (const re of akRegexes) {
      for (const m of segment.matchAll(re)) {
        const idx = m.index ?? 0;
        if (isClauseNegated(segment, idx)) continue;
        const claimed = m[1].toLowerCase();
        if (anchors.aks.has(claimed)) continue;
        // Allow explicitly labelled 8-graha Visti variant AK in the same local window
        const localWindow = segment.slice(Math.max(0, idx - 80), Math.min(segment.length, idx + m[0].length + 80));
        if (anchors.variantAks.has(claimed) && /\b(?:8-graha|eight-graha|visti|rahu-included)\b/i.test(localWindow)) {
          continue;
        }
        add(`ak_contradiction${scopeTag}: prose asserts AK "${claimed}" but deterministic AK${forSubject} is "${expectedList}"`);
      }
    }
  }

  // 3. Darakaraka (DK) contradiction check
  if (anchors.dks.size > 0) {
    const dkRegexes = [
      new RegExp(`\\b${GRAHA_CASE_PATTERN}\\s+(?:is\\s+(?:the\\s+|your\\s+|their\\s+)?)?(?:\\([^)]*\\)\\s*)?DK\\b`, 'g'),
      new RegExp(`\\b${GRAHA_PATTERN}\\s+(?:is\\s+(?:the\\s+|your\\s+|their\\s+)?)?(?:\\([^)]*\\)\\s*)?darakaraka\\b`, 'gi'),
      new RegExp(`\\b(?:[Dd]arakaraka|DK)(?:\\s*\\([^)]*\\))?\\s*(?:is|:|—|-)\\s*${GRAHA_CASE_PATTERN}\\b`, 'g'),
    ];
    const expectedList = [...anchors.dks].sort().join('/');
    for (const re of dkRegexes) {
      for (const m of segment.matchAll(re)) {
        const idx = m.index ?? 0;
        if (isClauseNegated(segment, idx)) continue;
        const claimed = m[1].toLowerCase();
        if (anchors.dks.has(claimed)) continue;
        const localWindow = segment.slice(Math.max(0, idx - 80), Math.min(segment.length, idx + m[0].length + 80));
        if (anchors.variantDks.has(claimed) && /\b(?:8-graha|eight-graha|visti|rahu-included)\b/i.test(localWindow)) {
          continue;
        }
        add(`dk_contradiction${scopeTag}: prose asserts DK "${claimed}" but deterministic DK${forSubject} is "${expectedList}"`);
      }
    }
  }
}

function detectAnchorContradictions(
  output: string,
  pooledAnchors: DeterministicAnchorSet,
  perSubjectAnchors: Map<string, DeterministicAnchorSet>,
): string[] {
  if (pooledAnchors.lagnas.size === 0 && pooledAnchors.aks.size === 0 && pooledAnchors.dks.size === 0) return [];

  // Strip inline markdown emphasis/code delimiters so `**Lagna:** Gemini` is checked cleanly.
  const plain = output.replace(/\*\*|__|[*`]/g, '');
  const contradictions: string[] = [];
  const seen = new Set<string>();
  const add = (msg: string) => {
    if (!seen.has(msg)) {
      seen.add(msg);
      contradictions.push(msg);
    }
  };

  const knownSubjects = [...perSubjectAnchors.keys()];
  if (knownSubjects.length > 1) {
    const clauses = splitAttributionClauses(plain, knownSubjects);
    for (const clause of clauses) {
      if (!clause.trim()) continue;
      const mentioned = findMentionedSubjects(clause, knownSubjects);
      if (mentioned.length === 1) {
        const subj = mentioned[0];
        const subjAnchors = perSubjectAnchors.get(subj);
        if (subjAnchors) {
          checkSegmentAgainstAnchors(clause, subjAnchors, subj, add);
          continue;
        }
      }
      checkSegmentAgainstAnchors(clause, pooledAnchors, undefined, add);
    }
    return contradictions;
  }

  checkSegmentAgainstAnchors(plain, pooledAnchors, undefined, add);
  return contradictions;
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

  const sectionRules = GUARDRAILS[input.sectionId] ?? [];
  const allGuardrailRules = [...GLOBAL_GUARDRAILS, ...sectionRules];
  const guardrailViolations = allGuardrailRules
    .filter((re) => assertsGuardrail(re, input.output))
    .map((re) => re.source);

  const subjectEntries = normalizeSubjectEngines(input);
  const allEngines = subjectEntries.flatMap((s) => s.engines);
  const engineFacts = extractKeyFactsFromEngines(allEngines);
  const fid = computeFidelity(input.output, engineFacts);
  const fidelityGate = fid.score >= PASS_CHART_FIDELITY ? 'pass' : fid.score >= MIN_CHART_FIDELITY ? 'warn' : 'fail';

  const deterministicAnchors = collectDeterministicAnchors(allEngines);
  const perSubjectAnchors = buildPerSubjectAnchorMap(subjectEntries);
  const hasDeterministicAnchors =
    deterministicAnchors.lagnas.size + deterministicAnchors.aks.size + deterministicAnchors.dks.size > 0;
  const anchorContradictions = detectAnchorContradictions(input.output, deterministicAnchors, perSubjectAnchors);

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
    anchor_contradiction_gate: hasDeterministicAnchors ? (anchorContradictions.length === 0 ? 'pass' : 'fail') : undefined,
    anchor_contradictions: anchorContradictions.length > 0 ? anchorContradictions : undefined,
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
