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
});
