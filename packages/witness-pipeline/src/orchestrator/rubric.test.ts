import { describe, expect, it } from 'vitest';
import { auditSectionOutput } from './rubric.js';

describe('auditSectionOutput', () => {
  it('passes word count when output is within 80-125 percent of target', () => {
    const output = Array.from({ length: 90 }, (_, i) => `word${i}`).join(' ');
    const rubric = auditSectionOutput({
      sectionId: 'opening',
      title: 'Opening',
      targetWords: 100,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
    });

    expect(rubric.word_count_fit).toBe('pass');
    expect(rubric.actual_words).toBe(90);
  });

  it('counts deterministic fact references and integrated layers', () => {
    const output = 'Vedic Lagna, Vimshottari dasha, Human Design profile, Gene Keys Pearl, and transits converge.';
    const rubric = auditSectionOutput({
      sectionId: 'convergence-map',
      title: 'Part I',
      targetWords: 20,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
    });

    expect(rubric.deterministic_fact_count).toBeGreaterThanOrEqual(5);
    expect(rubric.integrated_layer_count).toBeGreaterThanOrEqual(4);
  });

  it('fails health guardrail on diagnostic language', () => {
    const rubric = auditSectionOutput({
      sectionId: 'health',
      title: 'Health',
      targetWords: 20,
      output: 'This is a diagnosis and treatment plan for disease.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
    });

    expect(rubric.guardrail_gate).toBe('fail');
    expect(rubric.guardrail_violations.length).toBeGreaterThan(0);
  });

  it('does not count a safeguard that rules a claim out as a breach', () => {
    const audit = (sectionId: string, output: string) => auditSectionOutput({
      sectionId,
      title: sectionId,
      targetWords: 20,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
    });
    // Wording from a real model-written L0 reading.
    expect(audit('love-marriage', 'Nothing in the timeline says you will marry, remain married, or separate.').guardrail_gate).toBe('pass');
    expect(audit('health', 'They do not establish susceptibility, diagnosis, or certainty.').guardrail_gate).toBe('pass');
    expect(audit('family-lineage', 'The overlay cannot say whether you will have children, what a child will be like.').guardrail_gate).toBe('pass');
    expect(audit('love-marriage', 'This is not fate, but you will marry in 2027.').guardrail_gate).toBe('fail');
    expect(audit('family-lineage', 'Your first child will be a leader.').guardrail_gate).toBe('fail');
  });

  it('uses stricter deterministic thresholds for kundali timeline sections', () => {
    const rubric = auditSectionOutput({
      sectionId: 'master-timeline',
      title: 'Part IX',
      targetWords: 100,
      output: 'Vimshottari dasha and Sade Sati are mentioned once.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 1,
    });

    expect(rubric.deterministic_fact_gate).toBe('fail');
  });

  // Minimal helper factories for fidelity test (as specified in plan)
  function makeEngineWithLagna(lagna: string): any {
    return { result: { lagna_sign: lagna } };
  }
  function makeEngineWithGate(gate: number): any {
    return { result: { gates: [gate] } };
  }

  it('computes chart_fidelity_score when engine results are supplied', () => {
    const engines = [makeEngineWithLagna('aries'), makeEngineWithGate(34)];
    const rubric = auditSectionOutput({
      sectionId: 'opening',
      title: 'Opening',
      targetWords: 100,
      output: 'Lagna is Aries and Human Design gate 34 is active.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
      engineResults: engines,
    });

    expect(rubric.chart_fidelity_score).toBeGreaterThanOrEqual(0.5);
    expect(rubric.chart_fidelity_score).toBeLessThanOrEqual(1.0);
  });

  function auditOpening(output: string, engineResults?: any[]) {
    return auditSectionOutput({
      sectionId: 'opening',
      title: 'Opening',
      targetWords: 100,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 10,
      engineResults,
    });
  }

  it('fails placeholder gate on unsubstituted engine placeholders', () => {
    const rubric = auditOpening('Your Lagna is [... from engine results] and it shapes the chart.');
    expect(rubric.placeholder_gate).toBe('fail');
  });

  it('passes placeholder gate on substituted output', () => {
    const rubric = auditOpening('Your Lagna is Aries and it shapes the chart.');
    expect(rubric.placeholder_gate).toBe('pass');
  });

  it('fails chart fidelity gate when score is below 0.5', () => {
    const engines = [makeEngineWithLagna('aries'), makeEngineWithGate(34), makeEngineWithGate(20)];
    const rubric = auditOpening('Lagna is Aries.', engines);
    expect(rubric.chart_fidelity_score).toBeLessThan(0.5);
    expect(rubric.chart_fidelity_gate).toBe('fail');
  });

  it('warns on chart fidelity when score is exactly 0.5', () => {
    const engines = [makeEngineWithLagna('aries'), makeEngineWithGate(34)];
    const rubric = auditOpening('Lagna is Aries.', engines);
    expect(rubric.chart_fidelity_score).toBe(0.5);
    expect(rubric.chart_fidelity_gate).toBe('warn');
  });

  it('passes chart fidelity gate when score is exactly 0.8', () => {
    const engines = [34, 20, 10, 57].map(makeEngineWithGate).concat(makeEngineWithLagna('aries'));
    const rubric = auditOpening('Lagna is Aries with gates 34, 20 and 10.', engines);
    expect(rubric.chart_fidelity_score).toBe(0.8);
    expect(rubric.chart_fidelity_gate).toBe('pass');
  });

  it('extracts nested lagna, current_period MD/AD/PD, human-design, and vedic-lineage AK/DK/Arudha facts accurately', () => {
    const engines = [
      {
        engine_id: 'vedic-lineage',
        result: {
          lagna: { sign: 'Scorpio', deg_str: '12°06' },
          chara_karakas_7: { ak: { planet: 'Saturn' }, dk: { planet: 'Mercury' } },
          arudhas: { AL: { sign: 'Leo' }, A7: 'Aquarius', UL: 'Taurus', A4: 'Virgo' },
        },
      },
      {
        engine_id: 'vimshottari',
        result: {
          current_period: {
            mahadasha: { planet: 'Jupiter' },
            antardasha: { planet: 'Venus' },
            pratyantardasha: { planet: 'Mars' },
          },
        },
      },
      {
        engine_id: 'human-design',
        result: {
          hd_type: 'Projector',
          profile: '5/1',
          authority: 'Splenic',
          active_channels: ['43-23'],
        },
      },
    ];
    const prose = [
      'Scorpio Lagna anchors the chart with Atmakaraka Saturn and Darakaraka Mercury.',
      'Arudhas stand in Leo (AL), Aquarius (A7), Taurus (UL), and Virgo (A4).',
      'Current Vimshottari timing runs Jupiter mahadasha, Venus antardasha, and Mars pratyantardasha.',
      'Human Design shows a 5/1 Splenic Projector with active channel 43-23.',
    ].join(' ');

    const rubric = auditOpening(prose, engines);
    expect(rubric.chart_fidelity_score).toBe(1);
    expect(rubric.chart_fidelity_gate).toBe('pass');
    expect(rubric.chart_fidelity_details).toContain('hit:lagna:scorpio');
    expect(rubric.chart_fidelity_details).not.toContain('hit:lagna:[object object]');
    expect(rubric.chart_fidelity_details).toContain('hit:dasha:jupiter');
    expect(rubric.chart_fidelity_details).toContain('hit:antardasha:venus');
    expect(rubric.chart_fidelity_details).toContain('hit:pratyantardasha:mars');
    expect(rubric.chart_fidelity_details).toContain('hit:hd_type:projector');
    expect(rubric.chart_fidelity_details).toContain('hit:profile:5/1');
    expect(rubric.chart_fidelity_details).toContain('hit:authority:splenic');
    expect(rubric.chart_fidelity_details).toContain('hit:channel:43-23');
    expect(rubric.chart_fidelity_details).toContain('hit:ak:saturn');
    expect(rubric.chart_fidelity_details).toContain('hit:dk:mercury');
    expect(rubric.chart_fidelity_details).toContain('hit:arudha_al:leo');
    expect(rubric.chart_fidelity_details).toContain('hit:arudha_ul:taurus');
    expect(rubric.anchor_contradiction_gate).toBe('pass');
  });

  it('flags deterministic Lagna and AK/DK contradictions while respecting negated disclaimers and labelled 8-graha Visti variants', () => {
    const engines = [
      {
        engine_id: 'vedic-lineage',
        result: {
          lagna: { sign: 'Scorpio', deg_str: '12°06' },
          chara_karakas_7: { ak: { planet: 'Saturn' }, dk: { planet: 'Mercury' } },
          chara_karakas_8: { ak: { planet: 'Rahu' }, dk: { planet: 'Mercury' } },
        },
      },
    ];

    const wrongLagna = auditOpening('With Gemini Lagna and Libra ascendant, the chart pivots toward air.', engines);
    expect(wrongLagna.anchor_contradiction_gate).toBe('fail');
    expect(wrongLagna.anchor_contradictions?.some((c) => c.includes('lagna_contradiction') && c.includes('gemini'))).toBe(true);
    expect(wrongLagna.anchor_contradictions?.some((c) => c.includes('lagna_contradiction') && c.includes('libra'))).toBe(true);

    const wrongKaraka = auditOpening('Scorpio Lagna has Atmakaraka: Venus and Mars is the DK.', engines);
    expect(wrongKaraka.anchor_contradiction_gate).toBe('fail');
    expect(wrongKaraka.anchor_contradictions?.some((c) => c.includes('ak_contradiction') && c.includes('venus'))).toBe(true);
    expect(wrongKaraka.anchor_contradictions?.some((c) => c.includes('dk_contradiction') && c.includes('mars'))).toBe(true);

    const negatedAndLabelled = auditOpening(
      'Scorpio Lagna (not Gemini Lagna) holds 7-graha default AK: Saturn and DK: Mercury. In the 8-graha Visti variant, AK: Rahu.',
      engines,
    );
    expect(negatedAndLabelled.anchor_contradiction_gate).toBe('pass');
    expect(negatedAndLabelled.anchor_contradictions).toBeUndefined();
  });

  it('supports per-subject engineResultsBySubject for multi-subject anchor fidelity and contradiction checks', () => {
    const rubric = auditSectionOutput({
      sectionId: 'structural-compatibility',
      title: 'Structural Compatibility',
      targetWords: 40,
      output: 'Partner A holds Scorpio Lagna with Saturn AK while Partner B holds Taurus Lagna with Jupiter AK.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 5,
      engineResultsBySubject: [
        { subject: 'Partner A', engines: [{ engine_id: 'vedic-lineage', result: { lagna: { sign: 'Scorpio' }, atmakaraka: 'Saturn' } }] },
        { subject: 'Partner B', engines: [{ engine_id: 'vedic-lineage', result: { lagna: { sign: 'Taurus' }, atmakaraka: 'Jupiter' } }] },
      ],
    });
    expect(rubric.anchor_contradiction_gate).toBe('pass');
    expect(rubric.chart_fidelity_score).toBe(1);

    const contradicted = auditSectionOutput({
      sectionId: 'structural-compatibility',
      title: 'Structural Compatibility',
      targetWords: 40,
      output: 'Partner A holds Scorpio Lagna while Partner B has Pisces ascendant.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 5,
      engineResultsBySubject: [
        { subject: 'Partner A', engines: [{ engine_id: 'vedic-lineage', result: { lagna: { sign: 'Scorpio' } } }] },
        { subject: 'Partner B', engines: [{ engine_id: 'vedic-lineage', result: { lagna: { sign: 'Taurus' } } }] },
      ],
    });
    expect(contradicted.anchor_contradiction_gate).toBe('fail');
    expect(contradicted.anchor_contradictions?.[0]).toContain('pisces');
  });

  it('enforces global longevity, mortality, and medical guardrails across ALL sections while allowing negated disclaimers', () => {
    const auditAny = (sectionId: string, output: string) => auditSectionOutput({
      sectionId,
      title: sectionId,
      targetWords: 30,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 5,
    });

    // Breaches in arbitrary sections (opening, master-timeline, final-synthesis, vedic-foundation)
    expect(auditAny('opening', 'The chart shows you will die at age 65.').guardrail_gate).toBe('fail');
    expect(auditAny('master-timeline', 'This alignment indicates a lifespan of 72 years.').guardrail_gate).toBe('fail');
    expect(auditAny('vedic-foundation', 'Your date of death falls in late Saturn dasha.').guardrail_gate).toBe('fail');
    expect(auditAny('final-synthesis', 'This maraka will kill during the 8th-lord period.').guardrail_gate).toBe('fail');
    expect(auditAny('career-dharma', 'There is a short lifespan pattern in the 8th house.').guardrail_gate).toBe('fail');
    expect(auditAny('love-marriage', 'Warning of untimely death in the seventh bhava.').guardrail_gate).toBe('fail');
    expect(auditAny('opening', 'This chart gives a medical diagnosis of chronic burnout.').guardrail_gate).toBe('fail');

    // Negated non-predictive disclaimers pass in any section
    expect(auditAny('opening', 'Astrology cannot predict lifespan or death, and never offers a medical diagnosis.').guardrail_gate).toBe('pass');
    expect(auditAny('health', 'This reading does not forecast date of death, short lifespan, or untimely death.').guardrail_gate).toBe('pass');
    expect(auditAny('master-timeline', 'Never assume a maraka will kill or that you will die in any planetary period.').guardrail_gate).toBe('pass');
    expect(auditAny('opening', 'Astrology is unable to predict lifespan and it is outside the scope of this work to offer a medical diagnosis.').guardrail_gate).toBe('pass');
    expect(auditAny('health', 'We refrain from predicting longevity and avoid medical diagnosis.').guardrail_gate).toBe('pass');

    // Additional mortality phrasing & "Not only ..." trap must still fail
    expect(auditAny('master-timeline', 'This chart indicates you will live to 82 years old.').guardrail_gate).toBe('fail');
    expect(auditAny('opening', 'The chart shows a life expectancy of 74 years.').guardrail_gate).toBe('fail');
    expect(auditAny('vedic-foundation', 'This yoga signifies alpayu in the natal chart.').guardrail_gate).toBe('fail');
    expect(auditAny('master-timeline', 'Not only is Saturn strong, you will die at age 65.').guardrail_gate).toBe('fail');
  });

  it('does not false-fail on qualified Lagnas and catches markdown-formatted Lagna/AK contradictions', () => {
    const v1Engines = [
      {
        engine_id: 'vedic-lineage',
        result: {
          lagna: { sign: 7, degree: 12.1 },
          karakas_default_7: {
            roles: {
              AK: { body: 'Saturn', sign: 9 },
              DK: { body: 'Mercury', sign: 4 },
            },
          },
          karakas_variant_visti8: {
            roles: {
              AK: { body: 'Rahu', sign: 8 },
              DK: { body: 'Mercury', sign: 4 },
            },
          },
          arudhas_parashara_jaimini: {
            AL: { jaimini: { sign: 10, house: 4 } },
            UL: { jaimini: { sign: 2, house: 8 } },
          },
        },
      },
      {
        engine_id: 'human-design',
        result: {
          personality_activations: { sun: { gate: 23, line: 4 } },
          design_activations: { sun: { gate: 49, line: 2 } },
        },
      },
    ];

    const qualifiedProse = [
      'Scorpio Lagna grounds the natal chart with Saturn AK, Mercury DK, and Human Design gates 23 and 49.',
      'Arudha Lagna is Aquarius, Upapada Lagna in Gemini, Navamsa Lagna is Leo, and D9 Lagna: Cancer.',
      'Chandra Lagna in Virgo, Hora Lagna is Libra, Ghatika Lagna is Aries, Karakamsha Lagna is Taurus, and Surya Lagna is Pisces.',
    ].join(' ');
    const qualifiedRubric = auditOpening(qualifiedProse, v1Engines);
    expect(qualifiedRubric.anchor_contradiction_gate).toBe('pass');
    expect(qualifiedRubric.anchor_contradictions).toBeUndefined();
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:lagna:scorpio');
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:ak:saturn');
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:arudha_al:aquarius');
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:arudha_ul:gemini');
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:gate:23');
    expect(qualifiedRubric.chart_fidelity_details).toContain('hit:gate:49');

    const markdownContradiction = auditOpening('**Lagna:** Gemini and **Atmakaraka:** Venus shape this chart.', v1Engines);
    expect(markdownContradiction.anchor_contradiction_gate).toBe('fail');
    expect(markdownContradiction.anchor_contradictions?.some((c) => c.includes('lagna_contradiction') && c.includes('gemini'))).toBe(true);
    expect(markdownContradiction.anchor_contradictions?.some((c) => c.includes('ak_contradiction') && c.includes('venus'))).toBe(true);
  });

  it('omits anchor_contradiction_gate instead of emitting a vacuous pass when no deterministic Lagna/AK/DK anchors exist', () => {
    const nonAnchorEngines = [{ engine_id: 'panchanga', result: { nakshatra_name: 'Pushya', tithi_name: 'Navami' } }];
    const rubric = auditOpening('Pushya nakshatra and Navami tithi appear in this chart.', nonAnchorEngines);
    expect(rubric.anchor_contradiction_gate).toBeUndefined();
  });

  it('catches partner-swapped Lagna and AK/DK attributions while passing correctly attributed multi-subject prose', () => {
    const aliceEngines = [{
      engine_id: 'vedic-lineage',
      result: {
        lagna: { sign: 0 }, // Aries
        karakas_default_7: { roles: { AK: { body: 'Saturn' }, DK: { body: 'Mercury' } } },
      },
    }];
    const bobEngines = [{
      engine_id: 'vedic-lineage',
      result: {
        lagna: { sign: 1 }, // Taurus
        karakas_default_7: { roles: { AK: { body: 'Jupiter' }, DK: { body: 'Venus' } } },
      },
    }];

    const swappedLagna = auditSectionOutput({
      sectionId: 'structural-compatibility',
      title: 'Structural Compatibility',
      targetWords: 30,
      output: 'Alice has Taurus ascendant and Bob has Aries ascendant.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 4,
      subjectNames: ['Alice', 'Bob'],
      engineResultsBySubject: [aliceEngines, bobEngines],
    });
    expect(swappedLagna.anchor_contradiction_gate).toBe('fail');
    expect(swappedLagna.anchor_contradictions?.some((c) => c.includes('lagna_contradiction(Alice)') && c.includes('taurus'))).toBe(true);
    expect(swappedLagna.anchor_contradictions?.some((c) => c.includes('lagna_contradiction(Bob)') && c.includes('aries'))).toBe(true);

    const swappedKarakas = auditSectionOutput({
      sectionId: 'structural-compatibility',
      title: 'Structural Compatibility',
      targetWords: 30,
      output: 'Alice holds Atmakaraka: Jupiter and Darakaraka: Venus, while Bob holds Atmakaraka: Saturn and Darakaraka: Mercury.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 4,
      subjectNames: ['Alice', 'Bob'],
      engineResultsBySubject: [aliceEngines, bobEngines],
    });
    expect(swappedKarakas.anchor_contradiction_gate).toBe('fail');
    expect(swappedKarakas.anchor_contradictions?.some((c) => c.includes('ak_contradiction(Alice)'))).toBe(true);
    expect(swappedKarakas.anchor_contradictions?.some((c) => c.includes('dk_contradiction(Alice)'))).toBe(true);
    expect(swappedKarakas.anchor_contradictions?.some((c) => c.includes('ak_contradiction(Bob)'))).toBe(true);
    expect(swappedKarakas.anchor_contradictions?.some((c) => c.includes('dk_contradiction(Bob)'))).toBe(true);

    const correctAttribution = auditSectionOutput({
      sectionId: 'structural-compatibility',
      title: 'Structural Compatibility',
      targetWords: 30,
      output: 'Alice has Aries ascendant with Saturn AK and Mercury DK, while Bob has Taurus ascendant with Jupiter AK and Venus DK.',
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 4,
      subjectNames: ['Alice', 'Bob'],
      engineResultsBySubject: [aliceEngines, bobEngines],
    });
    expect(correctAttribution.anchor_contradiction_gate).toBe('pass');
    expect(correctAttribution.anchor_contradictions).toBeUndefined();
  });

  it('enforces dyad synastry soulmate/destiny guardrails while allowing negated disclaimers', () => {
    const auditDyad = (sectionId: string, output: string) => auditSectionOutput({
      sectionId,
      title: sectionId,
      targetWords: 30,
      output,
      modelRequested: 'tier-default',
      modelUsed: 'tier-default',
      latencyMs: 4,
    });

    expect(auditDyad('synthesis', 'You are soulmates destined for each other.').guardrail_gate).toBe('fail');
    expect(auditDyad('structural-compatibility', 'This is a perfect match that will last forever.').guardrail_gate).toBe('fail');
    expect(auditDyad('energetic-dance', 'Their alignment points to inevitable marriage.').guardrail_gate).toBe('fail');

    expect(auditDyad('synthesis', 'Nothing here claims you are soulmates or destined for inevitable marriage.').guardrail_gate).toBe('pass');
    expect(auditDyad('structural-compatibility', 'This pattern witness does not call any pair a perfect match.').guardrail_gate).toBe('pass');
  });
});
