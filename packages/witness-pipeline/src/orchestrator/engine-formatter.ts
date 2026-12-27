import type { SelemeneEngineOutput } from '../index.js';

export interface MultiSubjectEngineFormatterInput {
  subjectNames: string[];
  subjectRoles?: Array<{ role: string; label?: string; name: string }>;
  engineResultsBySubject: SelemeneEngineOutput[][];
  overlayWeights?: Record<string, number>;
}

export function formatEngineResultsForPrompt(
  engineResults: SelemeneEngineOutput[],
): string {
  const keyFacts = extractKeyFactsLine(engineResults);
  const blocks = engineResults.map((engine) => {
    const result = engine.result ?? {};
    return `### ${engine.engine_id}\n\n${jsonBlock(result)}`;
  });
  return `## Deterministic Engine Results\n\n### Key facts\n\n${keyFacts}\n\n${blocks.join('\n\n')}`;
}

/**
 * Format deterministic engine results for one or more subjects.
 * Preserves the exact single-subject format when `subjectNames.length <= 1`,
 * and formats every subject's engines under explicit subject headings when
 * `subjectNames.length > 1`.
 */
export function formatEngineResultsForSubjects(
  input: MultiSubjectEngineFormatterInput,
): string {
  if (input.subjectNames.length <= 1) {
    return formatEngineResultsForPrompt(input.engineResultsBySubject[0] ?? []);
  }

  const sections: string[] = ['## Deterministic Engine Results — All Subjects'];

  input.subjectNames.forEach((name, idx) => {
    const role = input.subjectRoles?.[idx];
    const roleSuffix = role ? ` (${role.role}${role.label ? `, ${role.label}` : ''})` : '';
    const engines = input.engineResultsBySubject[idx] ?? [];
    const keyFacts = extractKeyFactsLine(engines);
    const blocks = engines.length > 0
      ? engines.map((engine) => `#### ${engine.engine_id}\n\n${jsonBlock(engine.result ?? {})}`).join('\n\n')
      : 'No engine results supplied.';
    sections.push(`### Subject: ${name}${roleSuffix}\n\n#### Key facts\n\n${keyFacts}\n\n${blocks}`);
  });

  if (input.overlayWeights && Object.keys(input.overlayWeights).length > 0) {
    const weights = Object.entries(input.overlayWeights)
      .map(([k, v]) => `${k} ${v}`)
      .join(', ');
    sections.push(`### Shared overlay weights\n\n${weights}`);
  }

  return sections.join('\n\n');
}

function getResult(engines: SelemeneEngineOutput[], id: string): Record<string, unknown> {
  const r = engines.find((e) => e.engine_id === id)?.result;
  return typeof r === 'object' && r !== null ? (r as Record<string, unknown>) : {};
}

const ZODIAC_SIGNS = [
  'Aries', 'Taurus', 'Gemini', 'Cancer', 'Leo', 'Virgo',
  'Libra', 'Scorpio', 'Sagittarius', 'Capricorn', 'Aquarius', 'Pisces',
] as const;

function readSign(value: unknown): string | undefined {
  if (typeof value === 'number' && Number.isInteger(value) && value >= 0 && value <= 11) {
    return ZODIAC_SIGNS[value];
  }
  if (typeof value === 'string' && value.trim()) {
    const trimmed = value.trim();
    if (/^\d+$/.test(trimmed)) {
      const n = Number(trimmed);
      if (Number.isInteger(n) && n >= 0 && n <= 11) return ZODIAC_SIGNS[n];
    }
    return trimmed;
  }
  if (value && typeof value === 'object') {
    const obj = value as Record<string, unknown>;
    if (obj.jaimini && typeof obj.jaimini === 'object') {
      return readSign((obj.jaimini as Record<string, unknown>).sign);
    }
    return readSign(obj.sign ?? obj.sign_index);
  }
  return undefined;
}

function readPlanet(value: unknown): string | undefined {
  if (typeof value === 'string' && value.trim()) return value.trim();
  if (value && typeof value === 'object') {
    const obj = value as Record<string, unknown>;
    const p = obj.body ?? obj.planet;
    if (typeof p === 'string' && p.trim()) return p.trim();
  }
  return undefined;
}

function asObj(value: unknown): Record<string, unknown> {
  return value && typeof value === 'object' && !Array.isArray(value) ? (value as Record<string, unknown>) : {};
}

function extractKeyFactsLine(engines: SelemeneEngineOutput[]): string {
  const facts: string[] = [];

  const vedicKundali = getResult(engines, 'vedic-kundali');
  const vedicLineage = getResult(engines, 'vedic-lineage');
  const panchanga = getResult(engines, 'panchanga');
  const vimshottari = getResult(engines, 'vimshottari');
  const humanDesign = getResult(engines, 'human-design');
  const geneKeys = getResult(engines, 'gene-keys');
  const biofield = getResult(engines, 'biofield');

  const lagnaSign = readSign(vedicLineage.lagna) ?? readSign(vedicKundali.lagna) ?? readSign(vedicLineage.lagna_sign) ?? readSign(vedicKundali.lagna_sign);
  if (lagnaSign) facts.push(`Lagna ${lagnaSign}`);

  const karakas7 = asObj(
    vedicLineage.karakas_default_7 ?? vedicLineage.chara_karakas_7 ?? vedicLineage.chara_karakas
      ?? vedicKundali.karakas_default_7 ?? vedicKundali.chara_karakas_7 ?? vedicKundali.chara_karakas,
  );
  const k7Roles = asObj(karakas7.roles);
  const akPlanet = readPlanet(k7Roles.AK ?? karakas7.ak ?? karakas7.atmakaraka ?? vedicLineage.atmakaraka ?? vedicKundali.atmakaraka);
  const dkPlanet = readPlanet(k7Roles.DK ?? karakas7.dk ?? karakas7.darakaraka ?? vedicLineage.darakaraka ?? vedicKundali.darakaraka);
  if (akPlanet) facts.push(`AK(7-graha) ${akPlanet}`);
  if (dkPlanet) facts.push(`DK(7-graha) ${dkPlanet}`);

  const karakas8 = asObj(
    vedicLineage.karakas_variant_visti8 ?? vedicLineage.chara_karakas_8 ?? vedicLineage.visti_8_graha
      ?? vedicKundali.karakas_variant_visti8 ?? vedicKundali.chara_karakas_8 ?? vedicKundali.visti_8_graha,
  );
  const k8Roles = asObj(karakas8.roles);
  const ak8Planet = readPlanet(k8Roles.AK ?? karakas8.ak ?? karakas8.atmakaraka);
  const dk8Planet = readPlanet(k8Roles.DK ?? karakas8.dk ?? karakas8.darakaraka);
  if (ak8Planet) facts.push(`AK(8-graha Visti) ${ak8Planet}`);
  if (dk8Planet) facts.push(`DK(8-graha Visti) ${dk8Planet}`);

  const arudhas = asObj(
    vedicLineage.arudhas_parashara_jaimini ?? vedicLineage.arudhas ?? vedicLineage.arudha_padas
      ?? vedicKundali.arudhas_parashara_jaimini ?? vedicKundali.arudhas ?? vedicKundali.arudha_padas,
  );
  if (Object.keys(arudhas).length > 0) {
    const arudhaParts: string[] = [];
    for (const key of ['AL', 'A7', 'UL', 'A4']) {
      const sign = readSign(arudhas[key] ?? arudhas[key.toLowerCase()]);
      if (sign) arudhaParts.push(`${key} ${sign}`);
    }
    if (arudhaParts.length) facts.push(`Arudhas ${arudhaParts.join(', ')}`);
  }

  if (panchanga.nakshatra_name) facts.push(`nakshatra ${panchanga.nakshatra_name}`);
  if (panchanga.tithi_name) facts.push(`tithi ${panchanga.tithi_name}`);
  if (panchanga.vara_name) facts.push(`vara ${panchanga.vara_name}`);
  if (panchanga.yoga_name) facts.push(`yoga ${panchanga.yoga_name}`);

  const vcp = asObj(vimshottari.current_period ?? vedicLineage.dasha_snapshot ?? vedicLineage.current_period);
  const mdPlanet = readPlanet(vcp.mahadasha ?? vimshottari.mahadasha ?? vimshottari.current_mahadasha);
  const adPlanet = readPlanet(vcp.antardasha ?? vimshottari.antardasha);
  const pdPlanet = readPlanet(vcp.pratyantardasha ?? vimshottari.pratyantardasha);
  if (mdPlanet) facts.push(`dasha ${mdPlanet}`);
  if (adPlanet) facts.push(`antardasha ${adPlanet}`);
  if (pdPlanet) facts.push(`pratyantardasha ${pdPlanet}`);

  if (humanDesign.hd_type) facts.push(`HD type ${humanDesign.hd_type}`);
  if (humanDesign.profile) facts.push(`profile ${humanDesign.profile}`);
  if (humanDesign.authority) facts.push(`authority ${humanDesign.authority}`);

  const hdChannels = humanDesign.active_channels;
  if (Array.isArray(hdChannels) && hdChannels.length > 0) {
    const channels = hdChannels
      .map((c) => (typeof c === 'string' ? c : (c as Record<string, unknown>)?.channel ?? (c as Record<string, unknown>)?.name))
      .filter(Boolean)
      .join(', ');
    facts.push(`active channels ${channels}`);
  }

  const gkKeys = geneKeys.active_keys;
  if (Array.isArray(gkKeys) && gkKeys.length > 0) {
    const keys = gkKeys
      .map((k) => (typeof k === 'string' ? k : (k as Record<string, unknown>)?.key ?? (k as Record<string, unknown>)?.name))
      .filter(Boolean)
      .join(', ');
    facts.push(`gene keys ${keys}`);
  }

  const bfAreas = biofield.areas_of_attention;
  if (Array.isArray(bfAreas) && bfAreas.length > 0) {
    const areas = bfAreas
      .map((a) => (typeof a === 'string' ? a : (a as Record<string, unknown>)?.area ?? (a as Record<string, unknown>)?.name))
      .filter(Boolean)
      .join(', ');
    facts.push(`biofield attention ${areas}`);
  }

  return facts.length > 0 ? facts.join('; ') + '.' : 'No key facts extracted.';
}

function jsonBlock(value: unknown): string {
  return '```json\n' + JSON.stringify(value, null, 2) + '\n```';
}
