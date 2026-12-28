import { describe, it, expect } from 'vitest';
import { buildEngineFactsBlock, summariseEngine } from './engine-facts.js';
import type { SelemeneEngineOutput } from '../selemene/types.js';

const meta = { calculation_time_ms: 1, backend: 'native', precision_achieved: 'standard', cached: false, timestamp: 't', engine_version: '1' };
const hd = (): SelemeneEngineOutput => ({
  engine_id: 'human-design', witness_prompt: '', consciousness_level: 2, envelope_version: '1', metadata: { ...meta, backend: 'swiss-ephemeris' },
  result: {
    hd_type: 'Generator', profile: '2/4', authority: 'Sacral', definition: 'Split',
    defined_centers: ['Sacral', 'Throat'], active_channels: ['43-23'],
    personality_activations: { sun: { gate: 23, line: 4 }, earth: { gate: 43, line: 4 } },
    design_activations: { sun: { gate: 49, line: 2 }, earth: { gate: 4, line: 2 } },
  },
});
const vim = (): SelemeneEngineOutput => ({
  engine_id: 'vimshottari', witness_prompt: '', consciousness_level: 2, envelope_version: '1', metadata: meta,
  result: { birth_nakshatra: { name: 'Uttara Phalguni', number: 12 }, current_period: { mahadasha: { planet: 'Jupiter', start: '2026-09-09T21:39:58+00:00', end: '2042-09-09T21:39:58+00:00' } } },
});

describe('engine facts block', () => {
  it('retains all nine natal planet rows beyond the generic truncation boundary', () => {
    const names = ['Sun', 'Moon', 'Mars', 'Mercury', 'Jupiter', 'Venus', 'Saturn', 'Rahu', 'Ketu'];
    const planets = Object.fromEntries(names.map((name, i) => [name, {
      longitude: i * 30 + 1.25, sign: `Sign ${i}`, deg_str: '1°15', house: i + 1,
      nakshatra: `Nakshatra ${i}`, pada: 2, retrograde: false,
    }]));
    const output = summariseEngine({ ...hd(), engine_id: 'vedic-kundali', result: {
      ayanamsa: 'Lahiri', house_system: 'whole-sign', birth_time_confidence: 'approximate',
      lagna: { sign: 'Scorpio', deg_str: '12°06', nakshatra: 'Anuradha', pada: 3 }, planets,
    }});
    expect(output.length).toBeGreaterThan(400);
    expect(output).toContain('birth-time confidence approximate');
    for (const [i, name] of names.entries()) {
      expect(output).toContain(`${name}: longitude ${i * 30 + 1.25}`);
      expect(output).toContain(`house ${i + 1}; nakshatra Nakshatra ${i} pada 2`);
    }
  });
  it('renders one section per subject with role labels and chart facts', () => {
    const block = buildEngineFactsBlock({
      subjectNames: ['A', 'B'],
      subjectRoles: [{ role: 'business-partner', name: 'A', label: 'CEO' }, { role: 'business-partner', name: 'B' }],
      engineResultsBySubject: [[hd()], [vim()]],
    });
    expect(block).toContain('### A (business-partner, CEO)');
    expect(block).toContain('### B (business-partner)');
    expect(block).toContain('Type Generator');
    expect(block).toContain('Profile 2/4');
    expect(block).toContain('Personality activations (point gate.line) sun 23.4; earth 43.4');
    expect(block).toContain('Design activations (point gate.line) sun 49.2; earth 4.2');
    expect(block).toContain('Incarnation cross gates (P-Sun/P-Earth/D-Sun/D-Earth) 23.4 / 43.4 / 49.2 / 4.2');
    expect(block).toContain('mahadasha Jupiter 2026-09-09→2042-09-09');
    expect(block).toContain('[swiss-ephemeris]');
  });

  it('is deterministic and marks errors and moment-bound engines', () => {
    const errored: SelemeneEngineOutput = { engine_id: 'panchanga', _error: 'HTTP 500', result: null, witness_prompt: '', consciousness_level: 2, envelope_version: '1', metadata: meta };
    const moment: SelemeneEngineOutput = { engine_id: 'biorhythm', result: { physical: 0.1 }, witness_prompt: '', consciousness_level: 2, envelope_version: '1', metadata: meta };
    expect(summariseEngine(errored)).toBe('- panchanga: unavailable (HTTP 500)');
    expect(summariseEngine(moment)).toContain('moment-bound');
    const a = buildEngineFactsBlock({ subjectNames: ['X'], engineResultsBySubject: [[hd(), vim()]] });
    const b = buildEngineFactsBlock({ subjectNames: ['X'], engineResultsBySubject: [[hd(), vim()]] });
    expect(a).toBe(b);
  });

  it('binds each Gene Keys sphere to the Human Design activation it is read from, and lists the spheres not supplied', () => {
    const full = hd();
    Object.assign((full.result as any).personality_activations, { venus: { gate: 12, line: 3 }, mars: { gate: 51, line: 6 }, jupiter: { gate: 2, line: 1 } });
    Object.assign((full.result as any).design_activations, { moon: { gate: 30, line: 5 }, venus: { gate: 15, line: 2 }, mars: { gate: 64, line: 4 }, jupiter: { gate: 7, line: 6 } });
    const bound = summariseEngine(full);
    expect(bound).toContain("Gene Keys spheres (sphere key.line [activation it is read from]) Life's Work/Brand 23.4 [personality sun], Evolution 43.4 [personality earth], Radiance 49.2 [design sun], Purpose 4.2 [design earth], Attraction 30.5 [design moon], IQ 12.3 [personality venus], EQ 51.6 [personality mars], SQ 15.2 [design venus], Core/Vocation 64.4 [design mars], Culture 7.6 [design jupiter], Pearl 2.1 [personality jupiter]");
    expect(bound).not.toContain('not supplied (do not infer)');
    expect(summariseEngine(hd())).toContain('Gene Keys spheres not supplied (do not infer) Attraction, IQ, EQ, SQ, Core/Vocation, Culture, Pearl');
  });

  it("names each sphere's shadow, gift and siddhi from the gene-keys engine's all_activation_keys, and lists the spheres it does not cover", () => {
    const key = (source: string, key_number: number) => ({ source, key_number, line: 1, shadow: `S${key_number}`, gift: `G${key_number}`, siddhi: `D${key_number}` });
    const gk = (all_activation_keys?: unknown[]): SelemeneEngineOutput => ({ ...hd(), engine_id: 'gene-keys', result: { active_keys: [key('PersonalitySun', 23)], all_activation_keys } });
    const four = [key('PersonalitySun', 23), key('PersonalityEarth', 43), key('DesignSun', 49), key('DesignEarth', 4)];
    const rest = [key('DesignMoon', 30), key('PersonalityVenus', 12), key('PersonalityMars', 51), key('DesignVenus', 15), key('DesignMars', 64), key('DesignJupiter', 7), key('PersonalityJupiter', 2), key('DesignPluto', 60)];
    const full = summariseEngine(gk([...four, ...rest]));
    expect(full).toContain("Gene Keys sphere frequencies (sphere key: shadow → gift → siddhi) Life's Work/Brand 23: S23 → G23 → D23, Evolution 43: S43 → G43 → D43, Radiance 49: S49 → G49 → D49, Purpose 4: S4 → G4 → D4, Attraction 30: S30 → G30 → D30, IQ 12: S12 → G12 → D12, EQ 51: S51 → G51 → D51, SQ 15: S15 → G15 → D15, Core/Vocation 64: S64 → G64 → D64, Culture 7: S7 → G7 → D7, Pearl 2: S2 → G2 → D2");
    expect(full).not.toContain('not supplied (do not infer)');
    // Gate-only input: the engine returns the same four keys in both lists.
    expect(summariseEngine(gk(four))).toContain('Gene Keys sphere frequencies not supplied (do not infer) Attraction, IQ, EQ, SQ, Core/Vocation, Culture, Pearl');
    // A result from before the engine returned the field: the Key lines as before, nothing new.
    const before = summariseEngine(gk());
    expect(before).toContain('Key 23: S23 → G23 → D23');
    expect(before).not.toContain('Gene Keys sphere frequencies');
  });

  it('notes missing engine results for a subject instead of dropping the subject', () => {
    const block = buildEngineFactsBlock({ subjectNames: ['A', 'B'], engineResultsBySubject: [[hd()]] });
    expect(block).toContain('### B\n- no engine results supplied');
  });
});


describe('per-engine micro-interpretation additions', () => {
  const engine: SelemeneEngineOutput = {
    engine_id: 'vedic-kundali', witness_prompt: '', consciousness_level: 3, envelope_version: '1',
    metadata: { calculation_time_ms: 1, backend: 'swiss-ephemeris', precision_achieved: 'high', cached: false, timestamp: 't', engine_version: '1' },
    result: {
      ayanamsa: 'Lahiri',
      lagna: { sign: 'Scorpio', deg_str: '12°06', nakshatra: 'Anuradha' },
      planets: { Jupiter: { longitude: 15.25, sign: 'Cancer', dignity: 'Exalted', house: 9 } },
    },
  } as any;

  it('flattens engine fields with dotted paths and preserves values', async () => {
    const { buildEngineFieldsConsumed } = await import('./engine-facts.js');
    const fields = buildEngineFieldsConsumed(engine);
    expect(fields.engine_id).toBe('vedic-kundali');
    expect(fields.fields_used).toContain('ayanamsa');
    expect(fields.fields_used).toContain('lagna.sign');
    expect(fields.fields_used).toContain('planets.Jupiter.dignity');
    expect(fields.values_snapshot['planets.Jupiter.dignity']).toBe('Exalted');
    expect(fields.source_precision_label).toBe('high');
    expect(fields.backend).toBe('swiss-ephemeris');
  });

  it('respects a fieldsFilter predicate', async () => {
    const { buildEngineFieldsConsumed } = await import('./engine-facts.js');
    const fields = buildEngineFieldsConsumed(engine, p => p.startsWith('planets.Jupiter'));
    expect(fields.fields_used.every(f => f.startsWith('planets.Jupiter'))).toBe(true);
    expect(fields.fields_used).toContain('planets.Jupiter.dignity');
  });

  it('buildPerEngineMicroInterpretationPrompt returns prompt plus fields manifest', async () => {
    const { buildPerEngineMicroInterpretationPrompt } = await import('./engine-facts.js');
    const { prompt, fields } = buildPerEngineMicroInterpretationPrompt({
      engine, register: 'L4-L5', subject: 'Subject A', sectionTopic: 'Convergence Map',
    });
    expect(prompt).toContain('Subject: Subject A');
    expect(prompt).toContain('Engine: vedic-kundali');
    expect(prompt).toContain('Register: L4-L5');
    expect(prompt).toContain('Section topic: Convergence Map');
    expect(prompt).toContain('planets.Jupiter.dignity');
    expect(prompt).toContain('1–8 section-relevant micro-interpretations');
    expect(prompt).toContain('"source_field"');
    expect(prompt).toContain('"source_value"');
    expect(prompt).toContain('Never omit source_field, source_value, or interpretation_tradition');
    expect(fields.fields_used).toContain('planets.Jupiter.dignity');
  });

  it('is deterministic: same engine input → identical prompt and manifest', async () => {
    const { buildPerEngineMicroInterpretationPrompt } = await import('./engine-facts.js');
    const a = buildPerEngineMicroInterpretationPrompt({ engine, register: 'L1-L3', subject: 'S' });
    const b = buildPerEngineMicroInterpretationPrompt({ engine, register: 'L1-L3', subject: 'S' });
    expect(a).toEqual(b);
  });

  it('emits an explicit "no non-empty fields" line when the engine has no leaf values', async () => {
    const { buildPerEngineMicroInterpretationPrompt } = await import('./engine-facts.js');
    const empty: SelemeneEngineOutput = { ...engine, result: {} } as any;
    const { prompt, fields } = buildPerEngineMicroInterpretationPrompt({ engine: empty, register: 'L1-L3', subject: 'S' });
    expect(fields.fields_used).toEqual([]);
    expect(prompt).toContain('no non-empty fields consumed');
  });
});

describe('vedic-lineage deterministic anchor summarisation', () => {
  it('surfaces all Vedic Lineage anchors including 7-graha default, 8-graha Visti variant, shallow-DK, gender caveat, Gandanta, Arudhas, D10 Jupiter, 5th-lord, Akshaya Tritiya, Kala Chakra, and dated MD/AD/PD', () => {
    const lineage: SelemeneEngineOutput = {
      engine_id: 'vedic-lineage',
      witness_prompt: '',
      consciousness_level: 4,
      envelope_version: '1',
      metadata: { ...meta, backend: 'swiss-ephemeris', precision_achieved: 'high' },
      result: {
        lagna: { sign: 'Scorpio', deg_str: '12°06', lord: 'Mars', nakshatra: 'Anuradha', pada: 3 },
        chara_karakas_7: {
          ak: { planet: 'Saturn', sign: 'Capricorn', deg_str: '28°14' },
          dk: { planet: 'Mercury', sign: 'Leo', degree: 1.12, deg_str: '01°07' },
        },
        chara_karakas_8: {
          ak: { planet: 'Rahu', sign: 'Sagittarius', deg_str: '29°02' },
          dk: { planet: 'Mercury', sign: 'Leo', deg_str: '01°07' },
        },
        chart_gender: 'female',
        gandanta: [{ planet: 'Moon', junction: 'Cancer-Leo', deg_str: '29°40', type: 'water-fire' }],
        arudhas: { AL: { sign: 'Leo', house: 10 }, A7: 'Aquarius', UL: { sign: 'Taurus', house: 7 }, A4: 'Virgo' },
        d10_jupiter: { sign: 'Cancer', house: 9, dignity: 'Exalted', niche: 'advisory & teaching institutions' },
        fifth_lord_axis: { lord: 'Jupiter', sign: 'Cancer', house: 9, axis: '5-9 dharma-vidya' },
        personal_akshaya_tritiya: { sun_sign: 'Leo', moon_sign: 'Taurus', window: 'May 2027' },
        kala_chakra_synastry: { ak_to_dk: 'Saturn->Mercury', dk_to_ak: 'Mercury->Saturn', asymmetry: 'anchor-to-messenger' },
        dasha_snapshot: {
          as_of: '2026-12-27T00:00:00Z',
          mahadasha: { planet: 'Jupiter', start: '2024-01-01', end: '2040-01-01' },
          antardasha: { planet: 'Saturn', start: '2026-02-15', end: '2028-08-28' },
          pratyantardasha: { planet: 'Mercury', start: '2026-11-01', end: '2027-03-10' },
        },
      },
    };
    const out = summariseEngine(lineage);
    expect(out).toContain('Lagna Scorpio 12°06');
    expect(out).toContain('Chara Karakas (7-graha default): AK Saturn Capricorn 28°14; DK Mercury Leo 01°07 [shallow-DK flag');
    expect(out).toContain('Chara Karakas (8-graha Visti variant, Rahu-included): AK Rahu Sagittarius 29°02');
    expect(out).toContain('Gender-chart caveat: female-chart');
    expect(out).toContain('Gandanta flags: Moon Cancer-Leo 29°40 water-fire');
    expect(out).toContain('Parashara → Jaimini Arudhas: AL Leo H10; A7 Aquarius; UL Taurus H7; A4 Virgo');
    expect(out).toContain('D10 Jupiter sign niche: Cancer — H9 — Exalted — niche: advisory & teaching institutions');
    expect(out).toContain('5th-lord axis: lord Jupiter; Cancer; H9; axis 5-9 dharma-vidya');
    expect(out).toContain('Personal Akshaya Tritiya: Sun Leo; Moon Taurus; May 2027');
    expect(out).toContain('Kala Chakra AK↔DK synastry: AK→DK Saturn->Mercury; DK→AK Mercury->Saturn; asymmetry: anchor-to-messenger');
    expect(out).toContain('Dated MD/AD/PD snapshot (as of 2026-12-27): mahadasha Jupiter 2024-01-01→2040-01-01; antardasha Saturn 2026-02-15→2028-08-28; pratyantardasha Mercury 2026-11-01→2027-03-10');
    expect(out).not.toContain('Honest-empty lineage gaps');
  });

  it('emits honest-empty gap flags when vedic-lineage fields are absent', () => {
    const partial: SelemeneEngineOutput = {
      engine_id: 'vedic-lineage',
      witness_prompt: '',
      consciousness_level: 3,
      envelope_version: '1',
      metadata: meta,
      result: {
        lagna: { sign: 'Libra', deg_str: '05°10' },
        arudhas: { AL: 'Aries' },
      },
    };
    const out = summariseEngine(partial);
    expect(out).toContain('Lagna Libra 05°10');
    expect(out).toContain('Parashara → Jaimini Arudhas: AL Aries (not supplied: A7, UL, A4)');
    expect(out).toContain('Honest-empty lineage gaps (not supplied; do not invent):');
    expect(out).toContain('7-graha AK/DK');
    expect(out).toContain('8-graha Visti variant AK/DK');
    expect(out).toContain('D10 Jupiter sign niche');
    expect(out).toContain('Personal Akshaya Tritiya');
  });

  it('summarises canonical noesis.vedic-lineage.v1 per-subject profile accurately without dumping non-Gandanta points or false shallow-DK flags', () => {
    const v1Profile: SelemeneEngineOutput = {
      engine_id: 'vedic-lineage',
      witness_prompt: '',
      consciousness_level: 4,
      envelope_version: '1',
      metadata: { ...meta, backend: 'local-computation', precision_achieved: 'high' },
      result: {
        id: 'subject-a',
        lagna: { sign: 7, degree: 12.1 },
        karakas_default_7: {
          scheme: '7-graha',
          roles: {
            AK: { body: 'Saturn', degree: 28.23, age: 28.23, sign: 9 },
            DK: { body: 'Mercury', degree: 4.5, age: 4.5, sign: 4 },
          },
          shallow_dk: { flagged: false, threshold_deg: 2, dk_body: 'Mercury', dk_age_deg: 4.5 },
        },
        karakas_variant_visti8: {
          scheme: '8-graha-visti',
          status: 'available',
          roles: {
            AK: { body: 'Rahu', degree: 0.96, age: 29.04, sign: 8, reversed: true },
            DK: { body: 'Venus', degree: 2.0, age: 2.0, sign: 1 },
          },
          shallow_dk: { flagged: true, threshold_deg: 2, dk_body: 'Venus', dk_age_deg: 2.0 },
          gender_chart: 'female',
          gender_caveat: {
            natural_spouse_karaka: 'Jupiter',
            family_spouse_reference: '7th from Jupiter (spouse/family foundation in female charts)',
            romantic_suitor_reference: '7th from Venus (lovers/romantic arrival for all charts)',
          },
        },
        gandanta: {
          junction_width_deg: 3.333333,
          points: [
            { body: 'Lagna', sign: 7, degree: 12.1, in_gandanta: false, edge: null, near_boundary: false, diagnostic_flag: null },
            { body: 'Sun', sign: 4, degree: 15.0, in_gandanta: false, edge: null, near_boundary: false, diagnostic_flag: null },
            { body: 'Moon', sign: 3, degree: 29.5, in_gandanta: true, edge: 'water-end', near_boundary: false, diagnostic_flag: 'truth-testing-knot' },
            { body: 'Mars', sign: 0, degree: 3.6, in_gandanta: false, edge: null, near_boundary: true, distance_to_band_deg: 0.27, diagnostic_flag: null },
          ],
          flagged: [
            { body: 'Moon', sign: 3, degree: 29.5, in_gandanta: true, edge: 'water-end', diagnostic_flag: 'truth-testing-knot' },
          ],
          near_boundary: [
            { body: 'Mars', sign: 0, degree: 3.6, in_gandanta: false, near_boundary: true, distance_to_band_deg: 0.27 },
          ],
        },
        arudhas_parashara_jaimini: {
          AL: { parashara: { house: 1, sign: 7, lord: 'Mars' }, jaimini: { sign: 4, house: 10 } },
          A4: { parashara: { house: 4, sign: 10, lord: 'Saturn' }, jaimini: { sign: 5, house: 11 } },
          A7: { parashara: { house: 7, sign: 1, lord: 'Venus' }, jaimini: { sign: 10, house: 4 } },
          UL: { parashara: { house: 12, sign: 6, lord: 'Venus' }, jaimini: { sign: 1, house: 7 } },
        },
        specialization_niche: {
          fifth_house_sign: 11,
          fifth_lords: [{ body: 'Jupiter', sign: 8, house: 2, axis_signal: 'neutral' }],
          d10_jupiter: { sign: 8, lookup: { sign: 'Sagittarius', niche: null, status: 'open-unconfirmed' } },
        },
        personal_akshaya_tritiya: {
          jupiter_sign: 3,
          third_from_jupiter_sign: 5,
          lord: 'Mercury',
          active_md_or_ad: true,
          active_pd: false,
          pratyantardasha_scope: 'open-unconfirmed',
        },
        longevity_selector: { status: 'spec-only-not-emitted', guardrail: 'non-medical-non-mortality' },
      },
    };

    const out = summariseEngine(v1Profile);
    expect(out).toContain('Lagna Scorpio 12.10°');
    expect(out).toContain('Chara Karakas (7-graha default): AK Saturn Capricorn 28.23°; DK Mercury Leo 4.50°');
    expect(out).not.toContain('DK Mercury Leo 4.50° [shallow-DK');
    expect(out).toContain('Chara Karakas (8-graha Visti variant, Rahu-included): AK Rahu Sagittarius 0.96°; DK Venus Taurus 2.00° [shallow-DK flag: 2.00° <= 2°]');
    expect(out).toContain('Gender-chart caveat (female-chart): natural spouse karaka Jupiter');
    expect(out).toContain('Gandanta flags: Moon Cancer 29.50° water-end (truth-testing-knot) | near-boundary: Mars Aries 3.60° 0.27° from band');
    expect(out).not.toContain('"in_gandanta":false');
    expect(out).not.toContain('Sun Leo 15');
    expect(out).toContain('Parashara → Jaimini Arudhas: AL Leo H10 (Parashara H1 Scorpio lord Mars); A7 Aquarius H4 (Parashara H7 Taurus lord Venus); UL Taurus H7 (Parashara H12 Libra lord Venus); A4 Virgo H11 (Parashara H4 Aquarius lord Saturn)');
    expect(out).toContain('D10 Jupiter sign niche: Sagittarius — status open-unconfirmed (niche open-unconfirmed; do not invent)');
    expect(out).toContain('5th-lord axis (5th house Pisces): Jupiter Sagittarius H2 (neutral)');
    expect(out).toContain('Personal Akshaya Tritiya: Jupiter Cancer; 3rd-from-Jupiter Virgo; lord Mercury; active MD/AD yes; active PD no; pratyantardasha_scope: open-unconfirmed');
    expect(out).toContain('Longevity selector: spec-only-not-emitted');
  });

  it('summarises canonical noesis.vedic-lineage.v1 pair bundle layers (kala_chakra_synastry, cross_chart_arudhas, dig_vs_kala_chakra)', () => {
    const bundle: SelemeneEngineOutput = {
      engine_id: 'vedic-lineage',
      witness_prompt: '',
      consciousness_level: 4,
      envelope_version: '1',
      metadata: meta,
      result: {
        schema: 'noesis.vedic-lineage.v1',
        default_karaka_scheme: '7-graha',
        profiles: [
          { id: 'partner-a', lagna: { sign: 7, degree: 12.0 } },
          { id: 'partner-b', lagna: { sign: 1, degree: 8.5 } },
        ],
        kala_chakra_synastry: {
          default_7_graha: {
            scheme: '7-graha',
            asymmetry: 'one-sided',
            links: [
              { from_subject: 'partner-a', to_subject: 'partner-b', status: 'available', ak: { body: 'Saturn', sign: 9 }, dk: { body: 'Mars', sign: 0 }, anchored: true, direct_opposite: true },
              { from_subject: 'partner-b', to_subject: 'partner-a', status: 'available', ak: { body: 'Jupiter', sign: 3 }, dk: { body: 'Mercury', sign: 4 }, anchored: false },
            ],
          },
          variant_8_graha_visti: {
            scheme: '8-graha-visti',
            asymmetry: 'mutual-anchored',
            links: [
              { from_subject: 'partner-a', to_subject: 'partner-b', status: 'available', ak: { body: 'Rahu', sign: 8 }, dk: { body: 'Mercury', sign: 4 }, anchored: true, direct_opposite: true },
            ],
          },
        },
        cross_chart_arudhas: [
          { from_subject: 'partner-a', to_subject: 'partner-b', arudha: 'AL', sign: 4, in_partner_house: 4, stability: 'unchanged-in-samples' },
        ],
        dig_vs_kala_chakra: [
          { direction: 'East', dig_graha: 'Sun', kala_graha: 'Sun', kala_opposite: 'Venus' },
        ],
        longevity_selector: { status: 'spec-only-not-emitted', guardrail: 'non-medical-non-mortality' },
      },
    };
    const out = summariseEngine(bundle);
    expect(out).toContain('Schema noesis.vedic-lineage.v1');
    expect(out).toContain('Profile partner-a: Lagna Scorpio 12.00°');
    expect(out).toContain('Profile partner-b: Lagna Taurus 8.50°');
    expect(out).toContain('7-graha default (asymmetry: one-sided): partner-a AK Saturn (Capricorn) → partner-b DK Mars (Aries) [anchored/direct-opposite]');
    expect(out).toContain('8-graha Visti variant (asymmetry: mutual-anchored)');
    expect(out).toContain('Cross-chart Arudha locks: partner-a AL (Leo) -> partner-b H4 [unchanged-in-samples]');
    expect(out).toContain('Dig vs Kala Chakra wheel: East: Dig=Sun/Kala=Sun(opp Venus)');
    expect(out).toContain('Longevity selector: spec-only-not-emitted');
  });
});
