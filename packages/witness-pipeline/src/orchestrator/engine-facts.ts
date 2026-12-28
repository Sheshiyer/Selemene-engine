// ─── Engine Facts Block ───────────────────────────────────────────────
// Renders the deterministic engine results for every subject into a compact,
// prompt-safe block so each pass is grounded in chart facts rather than names.
// The orchestrator substitutes {{engine_facts}} in a pass template, or appends
// the block when the template declares no placeholder.

import type { SelemeneEngineOutput } from '../selemene/types.js';

export interface EngineFactsInput {
  subjectNames: string[];
  subjectRoles?: Array<{ role: string; label?: string; name: string }>;
  engineResultsBySubject: SelemeneEngineOutput[][];
  /** Max characters of raw JSON kept for engines without a dedicated summariser. */
  fallbackChars?: number;
}

type AnyRecord = Record<string, any>;

function asRecord(v: unknown): AnyRecord {
  return v && typeof v === 'object' && !Array.isArray(v) ? (v as AnyRecord) : {};
}

function fmtDate(iso: unknown): string {
  return typeof iso === 'string' ? iso.slice(0, 10) : '';
}

function summarisePanchanga(r: AnyRecord): string[] {
  const out: string[] = [];
  if (r.tithi_name) out.push(`Tithi ${r.tithi_name}`);
  if (r.nakshatra_name) out.push(`Nakshatra ${r.nakshatra_name}`);
  if (r.vara_name) out.push(`Vara ${r.vara_name}`);
  if (r.yoga_name) out.push(`Yoga ${r.yoga_name}`);
  if (r.karana_name) out.push(`Karana ${r.karana_name}`);
  return out;
}

function summariseVimshottari(r: AnyRecord): string[] {
  const out: string[] = [];
  const bn = asRecord(r.birth_nakshatra);
  if (bn.name) out.push(`Birth nakshatra ${bn.name}${bn.number ? ` (#${bn.number})` : ''}`);
  const cp = asRecord(r.current_period);
  for (const level of ['mahadasha', 'antardasha', 'pratyantardasha']) {
    const p = asRecord(cp[level]);
    if (p.planet) out.push(`${level} ${p.planet}${p.start ? ` ${fmtDate(p.start)}→${fmtDate(p.end)}` : ''}`);
  }
  const ups = Array.isArray(r.upcoming_transitions) ? r.upcoming_transitions.slice(0, 2) : [];
  for (const u of ups) {
    const t = asRecord(u);
    const label = t.planet ?? t.to ?? t.name;
    if (label) out.push(`upcoming ${t.level ?? 'transition'} ${label}${t.start ? ` ${fmtDate(t.start)}` : t.date ? ` ${fmtDate(t.date)}` : ''}`);
  }
  return out;
}

/**
 * Gene Keys spheres, each with the Human Design activation it is read from. Gene Key n is gate n.
 * Sphere, planet and side follow the publisher's table (genekeys.com/docs, "What planets does each
 * sphere of the Golden Path Profile correlate to?", read 28 Dec 2026): its "Natal" is the personality
 * side here, its "Pre-Natal / Design" the design side. The gene-keys engine's `active_keys` holds the
 * Sun and Earth keys only, so key and line for every sphere are bound from these activations.
 */
const GENE_KEYS_SPHERES: ReadonlyArray<readonly [sphere: string, side: 'personality' | 'design', planet: string]> = [
  ["Life's Work/Brand", 'personality', 'sun'],
  ['Evolution', 'personality', 'earth'],
  ['Radiance', 'design', 'sun'],
  ['Purpose', 'design', 'earth'],
  ['Attraction', 'design', 'moon'],
  ['IQ', 'personality', 'venus'],
  ['EQ', 'personality', 'mars'],
  ['SQ', 'design', 'venus'],
  ['Core/Vocation', 'design', 'mars'],
  ['Culture', 'design', 'jupiter'],
  ['Pearl', 'personality', 'jupiter'],
];

/** One fact naming every sphere whose activation is present, and one naming the spheres that are not. */
export function geneKeysSphereFacts(personality: AnyRecord, design: AnyRecord): string[] {
  const bound: string[] = [];
  const missing: string[] = [];
  for (const [sphere, side, planet] of GENE_KEYS_SPHERES) {
    const activation = asRecord((side === 'personality' ? personality : design)[planet]);
    if (Number.isInteger(activation.gate)) bound.push(`${sphere} ${activation.gate}.${activation.line ?? '?'} [${side} ${planet}]`);
    else missing.push(sphere);
  }
  if (!bound.length) return [];
  const out = [`Gene Keys spheres (sphere key.line [activation it is read from]) ${bound.join(', ')}`];
  if (missing.length) out.push(`Gene Keys spheres not supplied (do not infer) ${missing.join(', ')}`);
  return out;
}

/**
 * Shadow, gift and siddhi for each sphere, read from the gene-keys engine's `all_activation_keys`:
 * one entry per Human Design activation, its `source` written as side and planet ("DesignMoon").
 * A result from before the engine returned that field gives no facts here. A sphere whose entry
 * or names are missing is listed as not supplied.
 */
function geneKeysSphereFrequencyFacts(allActivationKeys: unknown): string[] {
  if (!Array.isArray(allActivationKeys)) return [];
  const bySource = new Map<string, AnyRecord>();
  for (const raw of allActivationKeys) {
    const entry = asRecord(raw);
    if (typeof entry.source === 'string') bySource.set(entry.source.toLowerCase(), entry);
  }
  const named: string[] = [];
  const missing: string[] = [];
  for (const [sphere, side, planet] of GENE_KEYS_SPHERES) {
    const entry = bySource.get(`${side}${planet}`) ?? {};
    const triad = [entry.shadow, entry.gift, entry.siddhi];
    if (Number.isInteger(entry.key_number) && triad.every((name) => typeof name === 'string' && name)) named.push(`${sphere} ${entry.key_number}: ${triad.join(' → ')}`);
    else missing.push(sphere);
  }
  if (!named.length) return [];
  const out = [`Gene Keys sphere frequencies (sphere key: shadow → gift → siddhi) ${named.join(', ')}`];
  if (missing.length) out.push(`Gene Keys sphere frequencies not supplied (do not infer) ${missing.join(', ')}`);
  return out;
}

function summariseHumanDesign(r: AnyRecord): string[] {
  const out: string[] = [];
  if (r.hd_type) out.push(`Type ${r.hd_type}`);
  if (r.profile) out.push(`Profile ${r.profile}`);
  if (r.authority) out.push(`Authority ${r.authority}`);
  if (r.definition) out.push(`Definition ${r.definition}`);
  if (Array.isArray(r.defined_centers) && r.defined_centers.length) out.push(`Defined centers ${r.defined_centers.join(', ')}`);
  if (Array.isArray(r.active_channels) && r.active_channels.length) out.push(`Channels ${r.active_channels.join(', ')}`);
  const pa = asRecord(r.personality_activations);
  const da = asRecord(r.design_activations);
  const gate = (a: AnyRecord) => (a.gate ? `${a.gate}.${a.line ?? '?'}` : '');
  const activationSummary = (activations: AnyRecord) => Object.entries(activations)
    .filter(([, activation]) => Number.isInteger(asRecord(activation).gate))
    .map(([point, activation]) => `${point} ${gate(asRecord(activation))}`);
  const personalityRows = activationSummary(pa);
  const designRows = activationSummary(da);
  if (personalityRows.length) out.push(`Personality activations (point gate.line) ${personalityRows.join('; ')}`);
  if (designRows.length) out.push(`Design activations (point gate.line) ${designRows.join('; ')}`);
  const cross = [gate(asRecord(pa.sun)), gate(asRecord(pa.earth)), gate(asRecord(da.sun)), gate(asRecord(da.earth))].filter(Boolean);
  if (cross.length === 4) out.push(`Incarnation cross gates (P-Sun/P-Earth/D-Sun/D-Earth) ${cross.join(' / ')}`);
  const gates = new Set<number>();
  for (const src of [pa, da]) for (const a of Object.values(src)) { const g = asRecord(a).gate; if (typeof g === 'number') gates.add(g); }
  if (gates.size) out.push(`Gates ${[...gates].sort((a, b) => a - b).join(' ')}`);
  out.push(...geneKeysSphereFacts(pa, da));
  return out;
}

function summariseGeneKeys(r: AnyRecord): string[] {
  const out: string[] = [];
  const seq = asRecord(r.activation_sequence);
  const pair = (k: string, label: string) => {
    const v = seq[k];
    if (Array.isArray(v) && v.length) out.push(`Source activation_sequence.${k} ${JSON.stringify(v)} (raw engine grouping; do not reinterpret as one conventional sphere placement)`);
  };
  pair('lifes_work', "Life's Work");
  pair('evolution', 'Evolution');
  pair('radiance', 'Radiance');
  pair('purpose', 'Purpose');
  const keys = Array.isArray(r.active_keys) ? r.active_keys.slice(0, 6) : [];
  for (const k of keys) {
    const key = asRecord(k);
    const id = key.key_number ?? key.key ?? key.gene_key ?? key.number ?? key.gate;
    const triad = [key.shadow, key.gift, key.siddhi].filter(Boolean).join(' → ');
    if (id && triad) out.push(`Key ${id}: ${triad}`);
  }
  out.push(...geneKeysSphereFrequencyFacts(r.all_activation_keys));
  return out;
}

function summariseNumerology(r: AnyRecord): string[] {
  const out: string[] = [];
  for (const k of ['life_path', 'expression', 'personality', 'birthday', 'soul_urge', 'chaldean_name']) {
    const v = asRecord(r[k]);
    if (v.value !== undefined) out.push(`${k.replace('_', ' ')} ${v.value}${v.is_master ? ' (master)' : ''}${v.meaning ? ` — ${v.meaning}` : ''}`);
  }
  return out;
}

function summariseTransits(r: AnyRecord): string[] {
  const out: string[] = [];
  const natal = Array.isArray(r.natal_positions) ? r.natal_positions : [];
  const natalStr = natal
    .map((p: AnyRecord) => `${p.planet} ${p.sign}${typeof p.degree_in_sign === 'number' ? ` ${p.degree_in_sign.toFixed(1)}°` : ''}${p.is_retrograde ? ' R' : ''}`)
    .join(', ');
  if (natalStr) out.push(`Natal positions ${natalStr}`);
  const ss = asRecord(r.sade_sati);
  if (ss.moon_sign) out.push(`Moon sign ${ss.moon_sign}; Sade Sati ${ss.is_active ? `active (${ss.phase ?? 'phase n/a'})` : 'not active'}; Saturn now in ${ss.saturn_sign ?? 'n/a'}`);
  if (r.period_quality) out.push(`Period quality ${typeof r.period_quality === 'string' ? r.period_quality : JSON.stringify(r.period_quality).slice(0, 160)}`);
  if (Array.isArray(r.retrograde_planets) && r.retrograde_planets.length) out.push(`Retrograde now ${r.retrograde_planets.join(', ')}`);
  return out;
}

/** Arithmetic derivation only; this does not assign house meanings or rulers. */
export function deriveWholeSignHouses(r: AnyRecord): string[] {
  const l = asRecord(r.lagna);
  if (r.house_system !== 'whole-sign' || !Number.isInteger(l.sign_index) ||
      l.sign_index < 0 || l.sign_index > 11 || typeof l.longitude !== 'number' ||
      !Number.isFinite(l.longitude) || l.longitude < 0 || l.longitude >= 360 ||
      Math.floor(l.longitude / 30) !== l.sign_index) return [];
  const signs = ['Aries', 'Taurus', 'Gemini', 'Cancer', 'Leo', 'Virgo',
    'Libra', 'Scorpio', 'Sagittarius', 'Capricorn', 'Aquarius', 'Pisces'];
  return Array.from({length:12},(_,i)=>`${i+1}=${signs[(l.sign_index+i)%12]}`).map(String);
}

const ZODIAC_SIGNS = [
  'Aries', 'Taurus', 'Gemini', 'Cancer', 'Leo', 'Virgo',
  'Libra', 'Scorpio', 'Sagittarius', 'Capricorn', 'Aquarius', 'Pisces',
] as const;

function signName(value: unknown): string | undefined {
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
    const obj = value as AnyRecord;
    return signName(obj.sign ?? obj.sign_index);
  }
  return undefined;
}

function formatDeg(obj: AnyRecord): string | undefined {
  if (typeof obj.deg_str === 'string' && obj.deg_str.trim()) return obj.deg_str.trim();
  const num = typeof obj.degree === 'number'
    ? obj.degree
    : typeof obj.degree_in_sign === 'number'
      ? obj.degree_in_sign
      : typeof obj.age === 'number'
        ? obj.age
        : undefined;
  return typeof num === 'number' && Number.isFinite(num) ? `${num.toFixed(2)}°` : undefined;
}

function readShallowDk(raw: unknown): { flagged: boolean; body?: string; ageDeg?: number } {
  if (typeof raw === 'boolean') return { flagged: raw };
  if (raw && typeof raw === 'object' && !Array.isArray(raw)) {
    const sd = raw as AnyRecord;
    return {
      flagged: Boolean(sd.flagged),
      body: typeof sd.dk_body === 'string' ? sd.dk_body : undefined,
      ageDeg: typeof sd.dk_age_deg === 'number' ? sd.dk_age_deg : undefined,
    };
  }
  return { flagged: false };
}

function formatKarakaEntry(entry: unknown): { planet?: string; detail?: string; isShallow?: boolean } {
  if (typeof entry === 'string' && entry.trim()) {
    return { planet: entry.trim(), detail: entry.trim() };
  }
  const obj = asRecord(entry);
  const planetRaw = obj.body ?? obj.planet;
  const planet = typeof planetRaw === 'string' && planetRaw.trim() ? planetRaw.trim() : undefined;
  if (!planet) return {};
  const deg = formatDeg(obj);
  const sign = signName(obj.sign);
  const parts = [planet, sign, deg].filter(Boolean);
  const numericAge = typeof obj.age === 'number'
    ? obj.age
    : typeof obj.degree === 'number'
      ? obj.degree
      : typeof obj.degree_in_sign === 'number'
        ? obj.degree_in_sign
        : undefined;
  const isShallow = Boolean(obj.is_shallow || obj.shallow || (numericAge !== undefined && numericAge <= 2));
  return { planet, detail: parts.join(' '), isShallow };
}

function summariseKalaChakraScheme(label: string, raw: unknown): string | undefined {
  const s = asRecord(raw);
  const links = Array.isArray(s.links) ? s.links : [];
  if (!links.length && !s.asymmetry) return undefined;
  const linkStrs = links.map((lnk: unknown) => {
    const l = asRecord(lnk);
    const ak = asRecord(l.ak);
    const dk = asRecord(l.dk);
    const akLabel = ak.body ? `${ak.body}${signName(ak.sign) ? ` (${signName(ak.sign)})` : ''}` : '?';
    const dkLabel = dk.body ? `${dk.body}${signName(dk.sign) ? ` (${signName(dk.sign)})` : ''}` : '?';
    const status = l.status === 'unavailable'
      ? 'unavailable'
      : l.anchored
        ? [
            'anchored',
            l.same_planet ? 'same-planet' : undefined,
            l.direct_opposite ? 'direct-opposite' : undefined,
            asRecord(l.sign_lord_linkage).ak_dispositor_opposite_dk ? 'ak-dispositor-opp-dk' : undefined,
            asRecord(l.sign_lord_linkage).dk_dispositor_opposite_ak ? 'dk-dispositor-opp-ak' : undefined,
          ].filter(Boolean).join('/')
        : 'unlinked';
    return `${l.from_subject ?? '?'} AK ${akLabel} → ${l.to_subject ?? '?'} DK ${dkLabel} [${status}]`;
  });
  return `${label} (asymmetry: ${s.asymmetry ?? 'unknown'}${s.stability ? `, ${s.stability}` : ''}): ${linkStrs.join('; ')}`;
}

function summariseVedicLineageAnchors(r: AnyRecord, includeHonestEmptyGaps: boolean): string[] {
  const out: string[] = [];
  const gaps: string[] = [];

  // 1. 7-graha default AK/DK (canonical karakas_default_7.roles.{AK,DK} + legacy fallbacks)
  const ck7 = asRecord(r.karakas_default_7 ?? r.chara_karakas_7 ?? r.chara_karakas ?? r.karakas);
  const ck7Roles = asRecord(ck7.roles);
  const ak7 = formatKarakaEntry(ck7Roles.AK ?? ck7.ak ?? ck7.atmakaraka ?? r.atmakaraka);
  const dk7 = formatKarakaEntry(ck7Roles.DK ?? ck7.dk ?? ck7.darakaraka ?? r.darakaraka);
  const shallow7Obj = readShallowDk(ck7.shallow_dk ?? r.shallow_dk);
  if (ak7.detail || dk7.detail) {
    const shallowFlag = shallow7Obj.flagged || (ck7.shallow_dk === undefined && r.shallow_dk === undefined && Boolean(dk7.isShallow));
    const dkText = dk7.detail
      ? `DK ${dk7.detail}${shallowFlag ? ' [shallow-DK flag: <=2° advisory unrootedness indicator]' : ''}`
      : 'DK not supplied';
    out.push(`Chara Karakas (7-graha default): AK ${ak7.detail ?? 'not supplied'}; ${dkText}`);
  } else if (includeHonestEmptyGaps) {
    gaps.push('7-graha AK/DK');
  }

  // 2. Optional labelled 8-graha Visti variant AK/DK (canonical karakas_variant_visti8.roles.{AK,DK} + legacy fallbacks)
  const ck8 = asRecord(r.karakas_variant_visti8 ?? r.chara_karakas_8 ?? r.visti_8_graha ?? r.karakas_8);
  const ck8Roles = asRecord(ck8.roles);
  const ak8 = formatKarakaEntry(ck8Roles.AK ?? ck8.ak ?? ck8.atmakaraka);
  const dk8 = formatKarakaEntry(ck8Roles.DK ?? ck8.dk ?? ck8.darakaraka);
  const shallow8Obj = readShallowDk(ck8.shallow_dk);
  if (ck8.status === 'unresolved-degree-tie') {
    out.push('Chara Karakas (8-graha Visti variant, Rahu-included): unresolved-degree-tie');
  } else if (ak8.detail || dk8.detail) {
    const shallowFlag8 = ck8.shallow_dk !== undefined ? shallow8Obj.flagged : Boolean(dk8.isShallow);
    const dk8Text = dk8.detail
      ? `DK ${dk8.detail}${shallowFlag8 ? ` [shallow-DK flag${shallow8Obj.ageDeg !== undefined ? `: ${shallow8Obj.ageDeg.toFixed(2)}° <= 2°` : ''}]` : ''}`
      : 'DK not supplied';
    out.push(`Chara Karakas (8-graha Visti variant, Rahu-included): AK ${ak8.detail ?? 'not supplied'}; ${dk8Text}`);
  } else if (includeHonestEmptyGaps) {
    gaps.push('8-graha Visti variant AK/DK');
  }

  // 3. Gender-chart / female-chart caveat (v1 karakas_variant_visti8.gender_chart/.gender_caveat + fallbacks)
  const vistiGenderCaveat = ck8.gender_caveat;
  const vistiGenderChart = typeof ck8.gender_chart === 'string' ? ck8.gender_chart : undefined;
  const genderCaveat = vistiGenderCaveat ?? r.gender_chart_caveat ?? r.female_chart_caveat;
  const chartGender = vistiGenderChart ?? (typeof r.chart_gender === 'string' ? r.chart_gender : typeof r.subject_gender === 'string' ? r.subject_gender : undefined);
  if (typeof genderCaveat === 'string' && genderCaveat.trim()) {
    out.push(`Gender-chart caveat: ${genderCaveat.trim()}`);
  } else if (genderCaveat && typeof genderCaveat === 'object' && !Array.isArray(genderCaveat)) {
    const gc = asRecord(genderCaveat);
    const parts = [
      gc.natural_spouse_karaka ? `natural spouse karaka ${gc.natural_spouse_karaka}` : undefined,
      gc.family_spouse_reference ? `family spouse: ${gc.family_spouse_reference}` : undefined,
      gc.romantic_suitor_reference ? `romantic arrival: ${gc.romantic_suitor_reference}` : undefined,
      gc.eighth_house_note,
    ].filter(Boolean);
    out.push(`Gender-chart caveat (${chartGender ?? 'female'}-chart): ${parts.join('; ')}`);
  } else if (genderCaveat === true || chartGender?.toLowerCase() === 'female') {
    out.push('Gender-chart caveat: female-chart traditional karaka nuance applies (weigh Jupiter/Mars alongside 7th lord and DK without rigid gender stereotypes)');
  }

  // 4. Gandanta flags (v1 gandanta.{flagged, near_boundary} — NEVER dump non-Gandanta points!)
  const gandanta = r.gandanta ?? r.gandanta_flags;
  if (Array.isArray(gandanta) && gandanta.length > 0) {
    const items = gandanta.map((g: unknown) => {
      if (typeof g === 'string') return g;
      const obj = asRecord(g);
      return [obj.body ?? obj.point ?? obj.planet, obj.junction ?? signName(obj.sign), formatDeg(obj), obj.edge ?? obj.type, obj.diagnostic_flag]
        .filter(Boolean)
        .join(' ');
    }).filter(Boolean);
    if (items.length) out.push(`Gandanta flags: ${items.join('; ')}`);
  } else if (gandanta && typeof gandanta === 'object' && !Array.isArray(gandanta)) {
    const gObj = asRecord(gandanta);
    if (Array.isArray(gObj.flagged) || Array.isArray(gObj.near_boundary)) {
      const flaggedItems = (Array.isArray(gObj.flagged) ? gObj.flagged : []).map((p: unknown) => {
        const obj = asRecord(p);
        return [
          obj.body ?? obj.planet ?? obj.point,
          signName(obj.sign),
          formatDeg(obj),
          obj.edge,
          obj.diagnostic_flag ? `(${obj.diagnostic_flag})` : undefined,
        ].filter(Boolean).join(' ');
      }).filter(Boolean);
      const nearItems = (Array.isArray(gObj.near_boundary) ? gObj.near_boundary : []).map((p: unknown) => {
        const obj = asRecord(p);
        const dist = typeof obj.distance_to_band_deg === 'number' ? `${obj.distance_to_band_deg.toFixed(2)}° from band` : undefined;
        return [obj.body ?? obj.planet ?? obj.point, signName(obj.sign), formatDeg(obj), dist].filter(Boolean).join(' ');
      }).filter(Boolean);
      const segments: string[] = [];
      segments.push(flaggedItems.length ? flaggedItems.join('; ') : 'none flagged');
      if (nearItems.length) segments.push(`near-boundary: ${nearItems.join('; ')}`);
      out.push(`Gandanta flags: ${segments.join(' | ')}`);
    } else if (gObj.active === false) {
      out.push('Gandanta flags: none active');
    } else if (Array.isArray(gObj.points) && gObj.points.length) {
      const flaggedOnly = gObj.points.filter((p: unknown) => typeof p === 'string' || asRecord(p).in_gandanta === true);
      if (flaggedOnly.length) {
        out.push(`Gandanta flags: ${flaggedOnly.map((p: unknown) => {
          if (typeof p === 'string') return p;
          const obj = asRecord(p);
          return [obj.body ?? obj.planet, signName(obj.sign), formatDeg(obj), obj.edge, obj.diagnostic_flag].filter(Boolean).join(' ');
        }).join('; ')}`);
      } else {
        out.push('Gandanta flags: none flagged');
      }
    } else if (includeHonestEmptyGaps) {
      gaps.push('Gandanta flags');
    }
  } else if (includeHonestEmptyGaps) {
    gaps.push('Gandanta flags');
  }

  // 5. Parashara → Jaimini Arudhas (AL/A7/UL/A4) (v1 arudhas_parashara_jaimini + fallbacks)
  const arudhas = asRecord(r.arudhas_parashara_jaimini ?? r.arudhas ?? r.arudha_padas);
  const arudhaKeys = ['AL', 'A7', 'UL', 'A4'] as const;
  const presentArudhas: string[] = [];
  const missingArudhas: string[] = [];
  for (const key of arudhaKeys) {
    const raw = arudhas[key] ?? arudhas[key.toLowerCase()];
    if (typeof raw === 'string' && raw.trim()) {
      presentArudhas.push(`${key} ${signName(raw) ?? raw.trim()}`);
    } else if (typeof raw === 'number') {
      const s = signName(raw);
      if (s) presentArudhas.push(`${key} ${s}`);
      else missingArudhas.push(key);
    } else if (raw && typeof raw === 'object') {
      const a = asRecord(raw);
      if (a.jaimini && typeof a.jaimini === 'object') {
        const j = asRecord(a.jaimini);
        const p = asRecord(a.parashara);
        const jSign = signName(j.sign);
        const pSign = signName(p.sign);
        const parts = [
          jSign,
          j.house ? `H${j.house}` : undefined,
          p.house || p.lord ? `(Parashara H${p.house ?? '?'} ${pSign ?? ''} lord ${p.lord ?? '?'})`.replace(/\s+/g, ' ') : undefined,
        ].filter(Boolean);
        if (parts.length) presentArudhas.push(`${key} ${parts.join(' ')}`);
        else missingArudhas.push(key);
      } else {
        const parts = [signName(a.sign), a.house ? `H${a.house}` : undefined, a.lord ? `lord ${a.lord}` : undefined].filter(Boolean);
        if (parts.length) presentArudhas.push(`${key} ${parts.join(' ')}`);
        else missingArudhas.push(key);
      }
    } else {
      missingArudhas.push(key);
    }
  }
  if (presentArudhas.length) {
    const missNote = missingArudhas.length ? ` (not supplied: ${missingArudhas.join(', ')})` : '';
    out.push(`Parashara → Jaimini Arudhas: ${presentArudhas.join('; ')}${missNote}`);
  } else if (includeHonestEmptyGaps) {
    gaps.push('Parashara → Jaimini Arudhas (AL/A7/UL/A4)');
  }

  // 6. D10 Jupiter sign niche (v1 specialization_niche.d10_jupiter.{sign, lookup} + fallbacks)
  const specNiche = asRecord(r.specialization_niche);
  const d10Jup = specNiche.d10_jupiter ?? r.d10_jupiter ?? asRecord(r.d10).jupiter ?? asRecord(r.dashamsa).jupiter;
  if (typeof d10Jup === 'string' && d10Jup.trim()) {
    out.push(`D10 Jupiter sign niche: ${d10Jup.trim()}`);
  } else if (d10Jup && typeof d10Jup === 'object') {
    const dj = asRecord(d10Jup);
    const lookup = asRecord(dj.lookup);
    const d10Sign = signName(lookup.sign ?? dj.sign);
    const nicheVal = lookup.niche !== undefined ? lookup.niche : dj.niche;
    const statusVal = typeof lookup.status === 'string' ? lookup.status : typeof dj.status === 'string' ? dj.status : undefined;
    if (d10Sign || nicheVal || statusVal) {
      if (nicheVal === null || statusVal === 'open-unconfirmed') {
        out.push(`D10 Jupiter sign niche: ${d10Sign ?? 'unknown'} — status ${statusVal ?? 'open-unconfirmed'} (niche open-unconfirmed; do not invent)`);
      } else {
        const parts = [
          d10Sign,
          dj.house ? `H${dj.house}` : undefined,
          dj.dignity,
          statusVal ? `status ${statusVal}` : undefined,
          nicheVal ? `niche: ${nicheVal}` : undefined,
        ].filter(Boolean);
        out.push(`D10 Jupiter sign niche: ${parts.join(' — ')}`);
      }
    } else if (includeHonestEmptyGaps) {
      gaps.push('D10 Jupiter sign niche');
    }
  } else if (includeHonestEmptyGaps) {
    gaps.push('D10 Jupiter sign niche');
  }

  // 7. 5th-lord axis (v1 specialization_niche.fifth_lords[] + fallbacks)
  const fifthLordsArr = Array.isArray(specNiche.fifth_lords) ? specNiche.fifth_lords : null;
  const fifthAxis = r.fifth_lord_axis ?? r.fifth_lord;
  if (fifthLordsArr && fifthLordsArr.length > 0) {
    const fifthHouseSign = signName(specNiche.fifth_house_sign);
    const entries = fifthLordsArr.map((fl: unknown) => {
      const f = asRecord(fl);
      return [
        f.body ?? f.lord,
        signName(f.sign),
        f.house ? `H${f.house}` : undefined,
        f.axis_signal ? `(${f.axis_signal})` : undefined,
      ].filter(Boolean).join(' ');
    }).filter(Boolean);
    out.push(`5th-lord axis${fifthHouseSign ? ` (5th house ${fifthHouseSign})` : ''}: ${entries.join('; ')}`);
  } else if (typeof fifthAxis === 'string' && fifthAxis.trim()) {
    out.push(`5th-lord axis: ${fifthAxis.trim()}`);
  } else if (fifthAxis && typeof fifthAxis === 'object') {
    const fa = asRecord(fifthAxis);
    const parts = [
      fa.lord ? `lord ${fa.lord}` : undefined,
      signName(fa.sign),
      fa.house ? `H${fa.house}` : undefined,
      fa.axis ? `axis ${fa.axis}` : undefined,
      fa.notes,
    ].filter(Boolean);
    if (parts.length) out.push(`5th-lord axis: ${parts.join('; ')}`);
    else if (includeHonestEmptyGaps) gaps.push('5th-lord axis');
  } else if (includeHonestEmptyGaps) {
    gaps.push('5th-lord axis');
  }

  // 8. Personal Akshaya Tritiya (v1 jupiter_sign/third_from_jupiter_sign/lord/active_md_or_ad/active_pd/pratyantardasha_scope + fallbacks)
  const at = r.personal_akshaya_tritiya ?? r.akshaya_tritiya;
  if (typeof at === 'string' && at.trim()) {
    out.push(`Personal Akshaya Tritiya: ${at.trim()}`);
  } else if (at && typeof at === 'object') {
    const a = asRecord(at);
    const jupS = signName(a.jupiter_sign);
    const thirdS = signName(a.third_from_jupiter_sign);
    if (jupS || thirdS || a.lord) {
      const parts = [
        jupS ? `Jupiter ${jupS}` : undefined,
        thirdS ? `3rd-from-Jupiter ${thirdS}` : undefined,
        a.lord ? `lord ${a.lord}` : undefined,
        typeof a.active_md_or_ad === 'boolean' ? `active MD/AD ${a.active_md_or_ad ? 'yes' : 'no'}` : undefined,
        typeof a.active_pd === 'boolean' ? `active PD ${a.active_pd ? 'yes' : 'no'}` : undefined,
        a.pratyantardasha_scope ? `pratyantardasha_scope: ${a.pratyantardasha_scope}` : undefined,
      ].filter(Boolean);
      out.push(`Personal Akshaya Tritiya: ${parts.join('; ')}`);
    } else {
      const parts = [
        a.sun_sign ? `Sun ${signName(a.sun_sign)}` : undefined,
        a.moon_sign ? `Moon ${signName(a.moon_sign)}` : undefined,
        a.tithi,
        a.window ?? a.dates,
        a.notes,
      ].filter(Boolean);
      if (parts.length) out.push(`Personal Akshaya Tritiya: ${parts.join('; ')}`);
      else if (includeHonestEmptyGaps) gaps.push('Personal Akshaya Tritiya');
    }
  } else if (includeHonestEmptyGaps) {
    gaps.push('Personal Akshaya Tritiya');
  }

  // 9. Kala Chakra AK↔DK synastry (v1 default_7_graha / variant_8_graha_visti + fallbacks)
  const kc = r.kala_chakra_synastry ?? r.kala_chakra;
  if (typeof kc === 'string' && kc.trim()) {
    out.push(`Kala Chakra AK↔DK synastry: ${kc.trim()}`);
  } else if (kc && typeof kc === 'object') {
    const k = asRecord(kc);
    if (k.default_7_graha || k.variant_8_graha_visti || Array.isArray(k.links)) {
      const schemeParts = [
        k.default_7_graha ? summariseKalaChakraScheme('7-graha default', k.default_7_graha) : undefined,
        k.variant_8_graha_visti ? summariseKalaChakraScheme('8-graha Visti variant', k.variant_8_graha_visti) : undefined,
        !k.default_7_graha && !k.variant_8_graha_visti && Array.isArray(k.links) ? summariseKalaChakraScheme(String(k.scheme ?? 'synastry'), k) : undefined,
      ].filter(Boolean);
      if (schemeParts.length) out.push(`Kala Chakra AK↔DK synastry: ${schemeParts.join(' | ')}`);
      else if (includeHonestEmptyGaps) gaps.push('Kala Chakra AK↔DK synastry');
    } else {
      const parts = [
        k.ak_to_dk ? `AK→DK ${k.ak_to_dk}` : undefined,
        k.dk_to_ak ? `DK→AK ${k.dk_to_ak}` : undefined,
        k.direction ? `direction ${k.direction}` : undefined,
        k.asymmetry ? `asymmetry: ${k.asymmetry}` : undefined,
        k.notes,
      ].filter(Boolean);
      if (parts.length) out.push(`Kala Chakra AK↔DK synastry: ${parts.join('; ')}`);
      else if (includeHonestEmptyGaps) gaps.push('Kala Chakra AK↔DK synastry');
    }
  } else if (includeHonestEmptyGaps) {
    gaps.push('Kala Chakra AK↔DK synastry');
  }

  // 10. Optional v1 pair/bundle layers: cross_chart_arudhas, dig_vs_kala_chakra, longevity_selector
  if (Array.isArray(r.cross_chart_arudhas) && r.cross_chart_arudhas.length > 0) {
    const locks = r.cross_chart_arudhas.map((item: unknown) => {
      const c = asRecord(item);
      return `${c.from_subject ?? '?'} ${c.arudha ?? '?'} (${signName(c.sign) ?? '?'}) -> ${c.to_subject ?? '?'} H${c.in_partner_house ?? '?'}${c.stability ? ` [${c.stability}]` : ''}`;
    });
    out.push(`Cross-chart Arudha locks: ${locks.join('; ')}`);
  }

  if (Array.isArray(r.dig_vs_kala_chakra) && r.dig_vs_kala_chakra.length > 0) {
    const wheel = r.dig_vs_kala_chakra.map((d: unknown) => {
      const e = asRecord(d);
      return `${e.direction}: Dig=${e.dig_graha}/Kala=${e.kala_graha}${e.kala_opposite ? `(opp ${e.kala_opposite})` : ''}`;
    });
    out.push(`Dig vs Kala Chakra wheel: ${wheel.join('; ')}`);
  }

  if (r.longevity_selector && typeof r.longevity_selector === 'object') {
    const ls = asRecord(r.longevity_selector);
    out.push(`Longevity selector: ${ls.status ?? 'spec-only-not-emitted'} (${ls.guardrail ?? 'non-medical-non-mortality'}; never emit lifespan, tier, or death prediction)`);
  }

  // 11. Dated MD/AD/PD snapshots
  const dasha = asRecord(r.dasha_snapshot ?? r.current_period ?? r.vimshottari);
  const dashaParts: string[] = [];
  for (const level of ['mahadasha', 'antardasha', 'pratyantardasha'] as const) {
    const rawLevel = dasha[level];
    if (typeof rawLevel === 'string' && rawLevel.trim()) {
      dashaParts.push(`${level} ${rawLevel.trim()}`);
    } else {
      const p = asRecord(rawLevel);
      if (p.planet) {
        const range = p.start || p.end ? ` ${fmtDate(p.start) || '?'}→${fmtDate(p.end) || '?'}` : '';
        dashaParts.push(`${level} ${p.planet}${range}`);
      }
    }
  }
  if (dashaParts.length) {
    const asOf = dasha.as_of ?? dasha.snapshot_date;
    out.push(`Dated MD/AD/PD snapshot${asOf ? ` (as of ${fmtDate(asOf)})` : ''}: ${dashaParts.join('; ')}`);
  } else if (includeHonestEmptyGaps) {
    gaps.push('dated MD/AD/PD snapshot');
  }

  if (includeHonestEmptyGaps && gaps.length) {
    out.push(`Honest-empty lineage gaps (not supplied; do not invent): ${gaps.join(', ')}`);
  }

  return out;
}

function summariseVedicKundali(r: AnyRecord): string[] {
  const l = asRecord(r.lagna);
  const lagnaSign = signName(l.sign ?? r.lagna_sign ?? r.lagna) ?? String(l.sign);
  const lagnaDeg = l.deg_str ?? formatDeg(l) ?? String(l.deg_str);
  const out = [`Ayanamsa ${r.ayanamsa}; houses ${r.house_system}; birth-time confidence ${r.birth_time_confidence}`,
    `Lagna ${lagnaSign} ${lagnaDeg}; lord ${l.lord ?? 'not supplied'}; element ${l.element ?? 'not supplied'}; nakshatra ${l.nakshatra} pada ${l.pada}`];
  const houses = deriveWholeSignHouses(r);
  if (houses.length) out.push(`Derived whole-sign house signs (count lagna sign as house 1; arithmetic from matching sign_index and longitude, not additional engine output): ${houses.join('; ')}. Do not infer an unsupplied house ruler or meaning from this table.`);
  for (const [name, raw] of Object.entries(asRecord(r.planets))) {
    const p = asRecord(raw);
    out.push(`${name}: longitude ${p.longitude}; ${signName(p.sign) ?? p.sign} ${p.deg_str}; house ${p.house}; nakshatra ${p.nakshatra} pada ${p.pada}; retrograde ${p.retrograde}`);
    out.push(`${name} source labels: sign lord ${p.sign_lord ?? 'not supplied'}; nakshatra lord ${p.nakshatra_lord ?? 'not supplied'}; dignity ${p.dignity ?? 'not supplied'}`);
  }
  const lineageAnchors = summariseVedicLineageAnchors(r, false);
  if (lineageAnchors.length) out.push(...lineageAnchors);
  return out;
}

function summariseVedicLineage(r: AnyRecord): string[] {
  // Support top-level noesis.vedic-lineage.v1 pair bundles containing `profiles[]`
  if (Array.isArray(r.profiles) && r.profiles.length > 0) {
    const out: string[] = [];
    if (r.schema) out.push(`Schema ${r.schema} (default karaka scheme: ${r.default_karaka_scheme ?? '7-graha'})`);
    for (const rawProfile of r.profiles) {
      const p = asRecord(rawProfile);
      const profileSummary = summariseVedicLineage(p);
      out.push(`Profile ${p.id ?? '?'}: ${profileSummary.join('; ')}`);
    }
    const bundleAnchors = summariseVedicLineageAnchors(
      {
        kala_chakra_synastry: r.kala_chakra_synastry,
        cross_chart_arudhas: r.cross_chart_arudhas,
        dig_vs_kala_chakra: r.dig_vs_kala_chakra,
        longevity_selector: r.longevity_selector,
      },
      false,
    );
    if (bundleAnchors.length) out.push(...bundleAnchors);
    return out;
  }

  const out: string[] = [];
  const l = asRecord(r.lagna);
  const lagnaSign = signName(r.lagna) ?? signName(r.lagna_sign);
  const lagnaDeg = formatDeg(l) ?? (typeof r.lagna_degree === 'string' ? r.lagna_degree : typeof r.lagna_degree === 'number' ? `${r.lagna_degree.toFixed(2)}°` : undefined);
  if (lagnaSign) {
    const parts = [
      `Lagna ${lagnaSign}${lagnaDeg ? ` ${lagnaDeg}` : ''}`,
      l.lord ? `lord ${l.lord}` : undefined,
      l.nakshatra ? `nakshatra ${l.nakshatra}${l.pada ? ` pada ${l.pada}` : ''}` : undefined,
    ].filter(Boolean);
    out.push(parts.join('; '));
  } else {
    out.push('Lagna: not supplied (honest-empty; do not invent)');
  }
  out.push(...summariseVedicLineageAnchors(r, true));
  return out;
}

const SUMMARISERS: Record<string, (r: AnyRecord) => string[]> = {
  'vedic-kundali': summariseVedicKundali,
  'vedic-lineage': summariseVedicLineage,
  panchanga: summarisePanchanga,
  vimshottari: summariseVimshottari,
  'human-design': summariseHumanDesign,
  'gene-keys': summariseGeneKeys,
  numerology: summariseNumerology,
  transits: summariseTransits,
};

/** Engines whose output is moment- or questionnaire-bound; listed but not narrated as birth facts. */
const NON_FACT_ENGINES = new Set(['biorhythm', 'vedic-clock', 'enneagram', 'tarot', 'i-ching', 'sacred-geometry', 'sigil-forge', 'biofield', 'face-reading', 'nadabrahman']);

export function summariseEngine(e: SelemeneEngineOutput, fallbackChars = 400): string {
  if (e._error) return `- ${e.engine_id}: unavailable (${e._error})`;
  const r = asRecord(e.result);
  const backend = e.metadata?.backend ? ` [${e.metadata.backend}]` : '';
  const precision = e.metadata?.precision_achieved ? ` (source precision label: ${e.metadata.precision_achieved}; not an independent accuracy assessment)` : ' (source precision label: not supplied)';
  const fn = SUMMARISERS[e.engine_id];
  if (fn) {
    const facts = fn(r);
    return facts.length ? `- ${e.engine_id}${backend}${precision}: ${facts.join('; ')}` : `- ${e.engine_id}${backend}: no summarisable facts`;
  }
  if (NON_FACT_ENGINES.has(e.engine_id)) return `- ${e.engine_id}${backend}: present (moment-bound; not a birth fact)`;
  return `- ${e.engine_id}${backend}: ${JSON.stringify(r).slice(0, fallbackChars)}`;
}

/** Render one block per subject. Deterministic: same input → same text. */
export function buildEngineFactsBlock(input: EngineFactsInput): string {
  const sections: string[] = [];
  input.subjectNames.forEach((name, i) => {
    const role = input.subjectRoles?.[i];
    const heading = role ? `${name} (${role.role}${role.label ? `, ${role.label}` : ''})` : name;
    const engines = input.engineResultsBySubject[i] ?? [];
    const lines = engines.length
      ? engines.map((e) => summariseEngine(e, input.fallbackChars))
      : ['- no engine results supplied'];
    sections.push(`### ${heading}\n${lines.join('\n')}`);
  });
  return sections.join('\n\n');
}


// ─── Per-engine micro-interpretation additions ────────────────────────
// Phase B additive surface for the reader-facing witness contract repair.
// buildEngineFactsBlock() remains the historical flat block used by voice
// prompts. buildPerEngineMicroInterpretationPrompt() and buildEngineFieldsConsumed()
// produce the private-map inputs required by the corrective plan §2.1 and
// evidence-map.ts.

/** Register band for the micro-interpretation prompt. */
export type RegisterBand = 'L1-L3' | 'L4-L5';

/**
 * Machine-readable manifest of which engine fields were consumed at
 * generation time. Feeds PrivateEvidenceMap.engine_facts_consumed.
 * Deterministic: same engine output in → same manifest out.
 */
export interface EngineFieldsConsumed {
  engine_id: string;
  fields_used: string[];
  values_snapshot: Record<string, unknown>;
  source_precision_label: string | null;
  backend: string;
}

/**
 * Flatten an engine result into a dotted-path record. Kept private to
 * this module because it is a light-weight private helper: it does not
 * try to be a full JSON-Pointer walker, only enough to name the leaves
 * a micro-interpretation is likely to cite.
 */
function flattenFields(result: unknown, prefix = '', out: Record<string, unknown> = {}, depth = 0): Record<string, unknown> {
  if (depth > 4 || result === null || result === undefined) return out;
  if (typeof result !== 'object') {
    if (prefix) out[prefix] = result;
    return out;
  }
  if (Array.isArray(result)) {
    result.slice(0, 12).forEach((v, i) => flattenFields(v, prefix ? `${prefix}.${i}` : String(i), out, depth + 1));
    return out;
  }
  for (const [k, v] of Object.entries(result as Record<string, unknown>)) {
    const nextPrefix = prefix ? `${prefix}.${k}` : k;
    if (v && typeof v === 'object') {
      flattenFields(v, nextPrefix, out, depth + 1);
    } else {
      out[nextPrefix] = v;
    }
  }
  return out;
}

/**
 * Compute a compact fields-consumed manifest for one engine output. The
 * `fieldsFilter` argument, when supplied, restricts fields to those whose
 * dotted path passes the predicate (used by section overlays to keep the
 * private map focused).
 */
export function buildEngineFieldsConsumed(
  engine: SelemeneEngineOutput,
  fieldsFilter?: (path: string) => boolean,
): EngineFieldsConsumed {
  const flat = flattenFields(engine.result);
  const filtered: Record<string, unknown> = {};
  for (const [k, v] of Object.entries(flat)) {
    if (v === null || v === undefined || v === '') continue;
    if (fieldsFilter && !fieldsFilter(k)) continue;
    filtered[k] = v;
  }
  return {
    engine_id: engine.engine_id,
    fields_used: Object.keys(filtered).sort(),
    values_snapshot: filtered,
    source_precision_label: engine.metadata?.precision_achieved ?? null,
    backend: engine.metadata?.backend ?? 'unknown',
  };
}

/**
 * Build a structured per-engine micro-interpretation prompt suitable for
 * a small LLM extraction call. Output is deliberately declarative — the
 * caller renders it inside its own instruction envelope, but this function
 * decides exactly which engine fields the interpretation is anchored to
 * and at which register band.
 *
 * This function performs NO LLM calls itself. It returns a plain string
 * plus the machine-readable manifest so the caller can attach both to the
 * private evidence map without recomputation.
 */
export function buildPerEngineMicroInterpretationPrompt(args: {
  engine: SelemeneEngineOutput;
  register: RegisterBand;
  subject: string;
  sectionTopic?: string;
  fieldsFilter?: (path: string) => boolean;
}): { prompt: string; fields: EngineFieldsConsumed } {
  const fields = buildEngineFieldsConsumed(args.engine, args.fieldsFilter);
  const factsList = fields.fields_used.length
    ? fields.fields_used.map(f => `- ${f} = ${JSON.stringify(fields.values_snapshot[f])}`).join('\n')
    : '- (no non-empty fields consumed for this engine)';
  const registerHint = args.register === 'L1-L3'
    ? 'Interpret strictly within traditional lineage vocabulary. Do not extend into modern framework attribution.'
    : 'Interpret within the framework vocabulary appropriate to this engine. Do not import external traditions.';
  const topicLine = args.sectionTopic ? `Section topic: ${args.sectionTopic}` : 'Section topic: (unspecified)';
  const prompt = [
    `Subject: ${args.subject}`,
    `Engine: ${args.engine.engine_id}`,
    `Register: ${args.register}`,
    topicLine,
    '',
    'Engine facts available for interpretation:',
    factsList,
    '',
    registerHint,
    '',
    'Task: produce a JSON array containing 1–8 section-relevant micro-interpretations. Select the most consequential supplied fields for this section; do not mechanically repeat every field.',
    'Every array entry MUST use exactly these keys and MUST include every key:',
    '{"engine_id":"<exact Engine value above>","claim":"<concise supported interpretation>","source_field":"<exact dotted field path from the supplied list>","source_value":"<exact supplied value as a string>","interpretation_tradition":"<named tradition or framework>","confidence":"direct|derived|framework-attributed|interpretive-synthesis","contradictions":[],"uncertainty_note":null}',
    'Do not rename source_field to field, field_path, source, or source_path. Do not rename source_value to value. Never omit source_field, source_value, or interpretation_tradition.',
    'For each interpretation, cite the exact engine field and value it derives from, name the tradition or framework, mark confidence using the enumeration above, and list any contradicting engine claims.',
    'Do not add meanings that no engine field supports. If a factual absence is meaningful, state it explicitly as an "absence" interpretation with confidence "direct".',
    'Return raw JSON only; no prose, no markdown fences.',
  ].join('\n');
  return { prompt, fields };
}
