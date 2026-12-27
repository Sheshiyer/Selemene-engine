import { describe, it, expect } from 'vitest';
import { formatEngineResultsForPrompt, formatEngineResultsForSubjects } from './engine-formatter.js';
import type { SelemeneEngineOutput } from '../index.js';

const sampleEngines: SelemeneEngineOutput[] = [
  {
    engine_id: 'panchanga',
    result: { tithi_name: 'Navami (Krishna)', nakshatra_name: 'Pushya' },
    witness_prompt: '',
    consciousness_level: 1,
    metadata: {
      calculation_time_ms: 0,
      backend: 'test',
      precision_achieved: 'test',
      cached: false,
      timestamp: new Date().toISOString(),
      engine_version: 'test',
    },
    envelope_version: '1.0',
  },
  {
    engine_id: 'vimshottari',
    result: {
      current_period: {
        mahadasha: { planet: 'Ketu' },
        antardasha: { planet: 'Mercury' },
        pratyantardasha: { planet: 'Moon' },
      },
    },
    witness_prompt: '',
    consciousness_level: 1,
    metadata: {
      calculation_time_ms: 0,
      backend: 'test',
      precision_achieved: 'test',
      cached: false,
      timestamp: new Date().toISOString(),
      engine_version: 'test',
    },
    envelope_version: '1.0',
  },
];

describe('formatEngineResultsForPrompt', () => {
  it('includes deterministic facts from each engine', () => {
    const out = formatEngineResultsForPrompt(sampleEngines);
    expect(out).toContain('panchanga');
    expect(out).toContain('Navami (Krishna)');
    expect(out).toContain('Pushya');
    expect(out).toContain('vimshottari');
    expect(out).toContain('Ketu');
    expect(out).toContain('Mercury');
    expect(out).toContain('Moon');
  });

  it('preserves single-subject format in formatEngineResultsForSubjects when subjectNames.length === 1', () => {
    const single = formatEngineResultsForSubjects({
      subjectNames: ['Subject A'],
      engineResultsBySubject: [sampleEngines],
    });
    expect(single).toBe(formatEngineResultsForPrompt(sampleEngines));
  });

  it('formats all subjects with role labels, vedic-lineage key facts, and shared overlay weights when subjectNames.length > 1', () => {
    const subjectA: SelemeneEngineOutput[] = [
      {
        ...sampleEngines[0],
        engine_id: 'vedic-lineage',
        result: {
          lagna: { sign: 'Scorpio', deg_str: '12°06' },
          chara_karakas_7: { ak: { planet: 'Saturn' }, dk: { planet: 'Mercury' } },
          arudhas: { AL: 'Leo', A7: 'Aquarius', UL: 'Taurus', A4: 'Virgo' },
        },
      },
      { ...sampleEngines[0], result: { nakshatra_name: 'Ashwini', tithi_name: 'Shukla Tritiya' } },
    ];
    const subjectB: SelemeneEngineOutput[] = [
      {
        ...sampleEngines[0],
        engine_id: 'vedic-lineage',
        result: {
          lagna: { sign: 'Taurus', deg_str: '08°44' },
          chara_karakas_7: { ak: { planet: 'Jupiter' }, dk: { planet: 'Venus' } },
        },
      },
      { ...sampleEngines[0], result: { nakshatra_name: 'Bharani', tithi_name: 'Krishna Panchami' } },
    ];
    const out = formatEngineResultsForSubjects({
      subjectNames: ['Partner A', 'Partner B'],
      subjectRoles: [
        { role: 'partner', name: 'Partner A', label: 'Primary' },
        { role: 'partner', name: 'Partner B' },
      ],
      engineResultsBySubject: [subjectA, subjectB],
      overlayWeights: { 'human-design': 1.0, vimshottari: 0.8 },
    });
    expect(out).toContain('## Deterministic Engine Results — All Subjects');
    expect(out).toContain('### Subject: Partner A (partner, Primary)');
    expect(out).toContain('### Subject: Partner B (partner)');
    expect(out).toContain('Lagna Scorpio');
    expect(out).toContain('AK(7-graha) Saturn');
    expect(out).toContain('DK(7-graha) Mercury');
    expect(out).toContain('Arudhas AL Leo, A7 Aquarius, UL Taurus, A4 Virgo');
    expect(out).toContain('Ashwini');
    expect(out).toContain('Lagna Taurus');
    expect(out).toContain('AK(7-graha) Jupiter');
    expect(out).toContain('Bharani');
    expect(out).toContain('Shared overlay weights');
    expect(out).toContain('human-design 1, vimshottari 0.8');
  });

  it('handles missing engine array for a subject cleanly in multi-subject mode', () => {
    const out = formatEngineResultsForSubjects({
      subjectNames: ['Partner A', 'Partner B'],
      engineResultsBySubject: [sampleEngines],
    });
    expect(out).toContain('### Subject: Partner B');
    expect(out).toContain('No engine results supplied.');
  });
});
