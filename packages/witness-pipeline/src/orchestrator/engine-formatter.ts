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

function readSign(value: unknown): string | undefined {
  if (typeof value === 'string' && value.trim()) return value.trim();
  if (value && typeof value === 'object') {
    const s = (value as Record<string, unknown>).sign;
    if (typeof s === 'string' && s.trim()) return s.trim();
  }
  return undefined;
}

function readPlanet(value: unknown): string | undefined {
  if (typeof value === 'string' && value.trim()) return value.trim();
  if (value && typeof value === 'object') {
    const p = (value as Record<string, unknown>).planet;
    if (typeof p === 'string' && p.trim()) return p.trim();
  }
  return undefined;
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

  const karakas7 = (vedicLineage.chara_karakas_7 ?? vedicLineage.chara_karakas ?? vedicKundali.chara_karakas_7 ?? vedicKundali.chara_karakas) as Record<string, unknown> | undefined;
  const akPlanet = readPlanet(karakas7?.ak ?? karakas7?.atmakaraka ?? vedicLineage.atmakaraka ?? vedicKundali.atmakaraka);
  const dkPlanet = readPlanet(karakas7?.dk ?? karakas7?.darakaraka ?? vedicLineage.darakaraka ?? vedicKundali.darakaraka);
  if (akPlanet) facts.push(`AK(7-graha) ${akPlanet}`);
  if (dkPlanet) facts.push(`DK(7-graha) ${dkPlanet}`);

  const arudhas = (vedicLineage.arudhas ?? vedicLineage.arudha_padas ?? vedicKundali.arudhas ?? vedicKundali.arudha_padas) as Record<string, unknown> | undefined;
  if (arudhas && typeof arudhas === 'object') {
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

  const vcp = (vimshottari.current_period ?? vedicLineage.dasha_snapshot ?? vedicLineage.current_period) as Record<string, unknown> | undefined;
  if (vcp?.mahadasha && typeof vcp.mahadasha === 'object' && vcp.mahadasha !== null) {
    const planet = (vcp.mahadasha as Record<string, unknown>).planet;
    if (planet) facts.push(`dasha ${planet}`);
  }
  if (vcp?.antardasha && typeof vcp.antardasha === 'object' && vcp.antardasha !== null) {
    const planet = (vcp.antardasha as Record<string, unknown>).planet;
    if (planet) facts.push(`antardasha ${planet}`);
  }
  if (vcp?.pratyantardasha && typeof vcp.pratyantardasha === 'object' && vcp.pratyantardasha !== null) {
    const planet = (vcp.pratyantardasha as Record<string, unknown>).planet;
    if (planet) facts.push(`pratyantardasha ${planet}`);
  }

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
