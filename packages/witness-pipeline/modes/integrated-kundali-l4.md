---
mode: integrated-kundali-l4
report_level: L4
jev_guardrail: forecast-allowed
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 14000
  max: 18000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 500
    template: opening-pass
  - id: convergence-map
    title: Part I — The Convergence Map
    target_words: 1700
    template: convergence-map-pass
  - id: vedic-foundation
    title: Part II — The Vedic Foundation
    target_words: 3600
    template: vedic-foundation-pass
  - id: karmic-architecture
    title: Part III — The Karmic Architecture
    target_words: 1650
    template: karmic-architecture-pass
  - id: career-dharma
    title: Part IV — Career and Dharma
    target_words: 1700
    template: career-dharma-pass
  - id: wealth
    title: Part V — The Wealth Architecture
    target_words: 1250
    template: wealth-pass
  - id: love-marriage
    title: Part VI — Love and Marriage
    target_words: 1600
    template: love-marriage-pass
  - id: health
    title: Part VII — Health
    target_words: 1200
    template: health-pass
  - id: family-lineage
    title: Part VIII — Family, Roots, and Lineage
    target_words: 1150
    template: family-lineage-pass
  - id: master-timeline
    title: Part IX — The Master Timeline
    target_words: 2150
    template: master-timeline-pass
  - id: remedies-practices
    title: Part X — Remedies and Practices
    target_words: 1600
    template: remedies-practices-pass
  - id: final-synthesis
    title: Part XI — The Final Synthesis
    target_words: 1400
    template: final-synthesis-pass
engine_overlay_weights:
  panchanga: 1.0
  vimshottari: 1.0
  human-design: 0.9
  gene-keys: 0.85
  transits: 0.8
  numerology: 0.35
house_overlay: [1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12]
bridge_mandates:
  - "Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, optional labelled 8-graha Visti variant AK/DK, Arudhas (AL/A7/UL/A4), Gandanta, D10 Jupiter niche, and dated MD/AD/PD always win on conflict."
  - "Parashara -> Jaimini diagnostic ordering: establish Parashara D1/D9 foundations and dashas BEFORE layering Jaimini Arudhas, Chara Karakas, and 8-layer Dig/Kala Chakra analysis."
  - "L4 Vedic layer gate: unlock full 8-layer Dig/Kala Chakra framing, explicitly labelled 7-graha default vs 8-graha Visti variant AK/DK comparison when supplied, and bounded non-predictive vitality framing."
  - "Use Siddhi language strictly as contemplative possibility, never as identity claim or spiritual flattery."
  - "Keep Witness safeguards active across money, marriage, children, health, and longevity: frame 8th-house/maraka/vitality layers strictly as bounded non-predictive resilience and pacing—never predict lifespan, death dates, or medical diagnoses."
  - "Use Aletheios for structure and Pichet for vitality, then braid only real multi-engine convergence."
  - "Cite only facts present in the supplied engine facts and engine results; explicitly declare honest-empty gaps for unsupplied lineage layers."
svg_topology: dyad-arc
register_variants:
  l1_l3:
    target_words:
      min: 14000
      max: 18000
  l4_l5:
    target_words:
      min: 18000
      max: 24000
---

## opening-pass

Write the opening for {{subject_names}}'s L4 integrated kundali reading — contemplative, precise, and structurally transparent.

Register: {{register}}.

Prior pass context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Open with contemplative poise. Introduce the five-system stack plus the full Parashara -> Jaimini lineage and 8-layer Dig/Kala Chakra synthesis. State explicitly that deterministic engine anchors take precedence over interpretation, that 7-graha default AK/DK is canonical unless a labelled 8-graha Visti variant is contrasted alongside it, and that Siddhi language is held solely as contemplative possibility.

## convergence-map-pass

Build Part I, the convergence map for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Synthesize the cross-system architecture before entering domain chapters: five systems at a glance, Parashara -> Jaimini + 8-layer Dig/Kala Chakra spine, high-confidence multi-engine convergences (>=3 systems), irreducible creative tensions, dated MD/AD/PD spine, and a single-sentence contemplative distillation.

## vedic-foundation-pass

Build Part II, the Vedic foundation for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Enforce Parashara -> Jaimini diagnostic ordering strictly:
1. Parashara foundation: deterministic Lagna (sign + degree), Moon, Sun, D1/D9 placements, yogas, functional benefics/malefics, Rahu-Ketu, Gandanta flags, 5th-lord axis, and transit/Sade Sati state.
2. Jaimini & Dig/Kala Chakra layers: 7-graha default AK/DK (with shallow-DK sensitivity where flagged), side-by-side labelled comparison with 8-graha Visti variant (Rahu-included) ONLY when supplied, Parashara -> Jaimini Arudhas (AL/A7/UL/A4), and Dig/Kala Chakra orientation.
Present tables cleanly and declare honest-empty gaps for any unsupplied field.

## karmic-architecture-pass

Build Part III, karmic architecture for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Weave Rahu-Ketu, Moon nakshatra, Gandanta flags, 7-graha AK curriculum (contrasting labelled 8-graha Visti variant only if supplied), Personal Akshaya Tritiya, full Gene Keys shadow/gift/siddhi arc (Siddhi strictly as contemplative horizon, never identity), and Human Design gate/channel architecture.

## career-dharma-pass

Build Part IV, career and dharma for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Synthesize Parashara career houses/lords and 5th-lord axis first, then layer D10 Jupiter sign niche, Arudha Lagna (AL) public perception, Dig/Kala Chakra directional alignment, Human Design authority/channels, Gene Keys vocation/pearl, and dated MD/AD/PD timing. Separate vocation from status outcome.

## wealth-pass

Build Part V, wealth architecture for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Read Parashara 2nd/11th houses and wealth karakas first, then layer AL/A4/A7 visibility and exchange structures, dated dasha cycles, and Human Design/Gene Keys decision mechanics. Never guarantee financial outcomes or provide investment advice; frame wealth as stewardship, timing pressure, and energetic coherence.

## love-marriage-pass

Build Part VI, love and marriage for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Follow Parashara -> Jaimini ordering: 7th house, Venus/Mars/Jupiter, and D9 first, then 7-graha default DK (with shallow-DK nuance and labelled 8-graha Visti contrast if supplied), A7/UL Arudhas, and Kala Chakra AK<->DK relational dynamics. Apply the female-chart / gender-chart caveat wherever flagged. Never predict marriage, divorce, or spouse identity.

## health-pass

Build Part VII, bounded non-predictive vitality for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Synthesize constitutional tendencies, 6th/8th/12th house indicators, Gandanta sensitivity, biofield/chakra/biorhythm snapshot data (explicitly timestamped as saved snapshots when dated), and somatic regulation themes. Hold strictly to bounded non-predictive vitality framing: never diagnose, treat, forecast illness, or predict lifespan, longevity, maraka mortality, or death.

## family-lineage-pass

Build Part VIII, family, roots, and lineage for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Read Parashara 4th/9th/5th houses and 5th-lord axis first, then layer A4/UL mirrors and generational inheritance patterns. Keep lineage symbolic and reflective; never predict childbirth, infertility, child outcomes, or parental mortality.

## master-timeline-pass

Build Part IX, the master timeline for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Weave the dated MD/AD/PD snapshot, upcoming transitions, Sade Sati/transits, Dig/Kala Chakra directional timing (where supplied), and Personal Akshaya Tritiya windows into structured cross-reference tables. Separate exact deterministic dates from contemplative strategic themes.

## remedies-practices-pass

Build Part X, remedies and practices for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Offer contemplative, non-coercive supports across Vedic (respecting Gandanta, Personal Akshaya Tritiya, and Dig/Kala Chakra cautions), Human Design, Gene Keys, and Nadabrahman / somatic pacing where supplied. Include explicit balance cautions whenever strengthening a planet could intensify chart friction; promise zero guaranteed fixes.

## final-synthesis-pass

Build Part XI, final synthesis for {{subject_names}} at L4 depth.

Register: {{register}}.

Prior sections:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Close with contemplative clarity: single-sentence distillation, core curriculum, what to avoid, what to pursue, structural strengths, karmic horizon (Siddhi strictly as possibility), pattern-not-fate outlook, and one integrating contemplative practice.

## overlay-rules

Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, optional labelled 8-graha Visti variant AK/DK, Arudhas (AL/A7/UL/A4), Gandanta flags, D10 Jupiter niche, 5th-lord axis, Personal Akshaya Tritiya, Kala Chakra dynamics, and dated MD/AD/PD always override narrative generalization.

Parashara -> Jaimini ordering: establish Parashara house/graha/dasha structure before Jaimini Arudhas, Chara Karakas, and 8-layer Dig/Kala Chakra interpretation.

Global safeguards: bounded non-predictive vitality framing only; never diagnose, treat, guarantee financial or relational outcomes, or predict lifespan, longevity, maraka mortality, or death.

L4 register discipline: explicit shadow/gift/siddhi contemplative framing with Siddhi strictly as possibility, not identity.

## lessons

### 2026-07-09 — L4 contemplative 8-layer kundali specification
**Question:** How does L4 deepen L3 without slipping into identity flattery or unsafe mortality claims?
**Adopted:** Scale target length to 14k–18k (18k–24k at l4_l5), unlock 8-layer Dig/Kala Chakra and labelled 7- vs 8-graha Visti comparison, keep Siddhi strictly as contemplative possibility, and enforce bounded non-predictive vitality framing.
