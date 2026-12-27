---
mode: integrated-kundali-l3
report_level: L3
jev_guardrail: forecast-allowed
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 12000
  max: 16000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 450
    template: opening-pass
  - id: convergence-map
    title: Part I — The Convergence Map
    target_words: 1400
    template: convergence-map-pass
  - id: vedic-foundation
    title: Part II — The Vedic Foundation
    target_words: 3100
    template: vedic-foundation-pass
  - id: karmic-architecture
    title: Part III — The Karmic Architecture
    target_words: 1350
    template: karmic-architecture-pass
  - id: career-dharma
    title: Part IV — Career and Dharma
    target_words: 1450
    template: career-dharma-pass
  - id: wealth
    title: Part V — The Wealth Architecture
    target_words: 1050
    template: wealth-pass
  - id: love-marriage
    title: Part VI — Love and Marriage
    target_words: 1350
    template: love-marriage-pass
  - id: health
    title: Part VII — Health
    target_words: 950
    template: health-pass
  - id: family-lineage
    title: Part VIII — Family, Roots, and Lineage
    target_words: 950
    template: family-lineage-pass
  - id: master-timeline
    title: Part IX — The Master Timeline
    target_words: 1750
    template: master-timeline-pass
  - id: remedies-practices
    title: Part X — Remedies and Practices
    target_words: 1300
    template: remedies-practices-pass
  - id: final-synthesis
    title: Part XI — The Final Synthesis
    target_words: 1100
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
  - "Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, Arudhas (AL/A7/UL/A4), Gandanta flags, D10 Jupiter niche, and dated MD/AD/PD always win over generated narrative on conflict."
  - "Parashara -> Jaimini diagnostic ordering: establish Parashara D1/D9 Lagna, Moon, houses, yogas, and dashas BEFORE layering Jaimini AK/DK, Arudhas (AL/A7/UL/A4), and lineage markers."
  - "L3 Vedic layer gate: unlock full Parashara -> Jaimini Arudhas (AL/A7/UL/A4), D10 Jupiter sign niche, 5th-lord axis, Gandanta flags, Personal Akshaya Tritiya, shallow-DK nuance, and the female-chart / gender-chart caveat wherever supplied (honest-empty when absent)."
  - "Allow deeper interpretive synthesis when multiple deterministic engines genuinely converge; full shadow/gift/siddhi spectrum is permitted when anchored in supplied Gene Keys."
  - "Keep Witness safeguards active across money, marriage, children, health, and longevity: never predict lifespan, death, maraka fatalities, disease, or guaranteed outcomes."
  - "Use Aletheios for structure and Pichet for vitality, then braid only real convergence."
  - "Cite only facts present in the supplied engine facts and engine results; explicitly state when a lineage layer is not supplied."
svg_topology: dyad-arc
register_variants:
  l1_l3:
    target_words:
      min: 12000
      max: 16000
    overrides:
      - pass_id: final-synthesis
        template: final-synthesis-pass-l1-l3
  l4_l5:
    target_words:
      min: 17000
      max: 22000
---

## opening-pass

Write the opening for {{subject_names}}'s L3 integrated kundali reading — substantive, disciplined, and multi-layered.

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

Open with a grounded, respectful tone. Name the five-system stack plus the Parashara -> Jaimini lineage layer (Arudhas, 7-graha AK/DK, Gandanta, D10 Jupiter niche, Personal Akshaya Tritiya where supplied). State that deterministic anchors take precedence over narrative synthesis and that no predictions are made in the opening.

## convergence-map-pass

Build Part I, the convergence map for {{subject_names}} at L3 depth.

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

Map all supplied systems before domain analysis: five systems at a glance, Parashara -> Jaimini structural spine, master convergence grounded in at least three engines, divergence/creative friction, dated MD/AD/PD timing spine, and a single-sentence distillation.

## vedic-foundation-pass

Build Part II, the Vedic foundation for {{subject_names}} at L3 depth.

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
1. Parashara foundation: deterministic Lagna (sign + degree), Moon, Sun, D1/D9 placements, yogas, functional benefics/malefics, Rahu-Ketu, Gandanta flags (when supplied), 5th-lord axis, and Sade Sati/transit state.
2. Jaimini & lineage overlay: 7-graha default AK/DK (noting any shallow-DK flag explicitly) and Parashara -> Jaimini Arudhas (AL/A7/UL/A4).
Use crisp table-like clarity and declare honest-empty gaps for any lineage field not supplied in the engines.

## karmic-architecture-pass

Build Part III, karmic architecture for {{subject_names}} at L3 depth.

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

Integrate Rahu-Ketu, Moon nakshatra, Gandanta flags (where supplied), 7-graha Atmakaraka curriculum, Personal Akshaya Tritiya, and Gene Keys shadow/gift/siddhi dynamics alongside Human Design channels. Keep karmic language symbolic and reflective, never literal fate.

## career-dharma-pass

Build Part IV, career and dharma for {{subject_names}} at L3 depth.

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

Start with Parashara 10th/9th/6th houses and 5th-lord axis, then layer D10 Jupiter sign niche and Arudha Lagna (AL) public projection (where supplied), braided with Human Design mechanics, Gene Keys vocation/pearl, and dated MD/AD/PD timing. Offer directional niches and structural fit rather than rigid job prescriptions.

## wealth-pass

Build Part V, wealth architecture for {{subject_names}} at L3 depth.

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

Read Parashara 2nd/11th houses and wealth karakas first, then layer AL/A4/A7 resource and visibility dynamics (where supplied), dated dasha pacing, and Human Design/Gene Keys decision patterns. Never guarantee financial outcomes, inheritance, or investment gains; frame money as capacity, leverage, and risk hygiene.

## love-marriage-pass

Build Part VI, love and marriage for {{subject_names}} at L3 depth.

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

Follow Parashara -> Jaimini ordering: read 7th house, Venus/Mars/Jupiter, and D9 first, then layer 7-graha Darakaraka (noting shallow-DK nuance if flagged) and A7/UL Arudhas (where supplied). Apply the female-chart / gender-chart caveat whenever supplied so traditional karakas are weighed with nuance and without stereotype. Never predict marriage, divorce, or spouse identity.

## health-pass

Build Part VII, health and vitality for {{subject_names}} at L3 depth.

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

Examine constitutional tendencies, 6th/8th/12th house load indicators, Gandanta sensitivity (where supplied), biofield/vitality context, and somatic regulation patterns. Never diagnose, prescribe treatment, forecast disease, or make any claim about lifespan, longevity, maraka mortality, or death.

## family-lineage-pass

Build Part VIII, family, roots, and lineage for {{subject_names}} at L3 depth.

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

Read Parashara 4th/9th/5th houses and 5th-lord axis first, then layer A4/UL domestic and lineage mirrors (where supplied). Frame inherited patterns symbolically; never predict childbirth, infertility, child outcomes, or parental mortality.

## master-timeline-pass

Build Part IX, the master timeline for {{subject_names}} at L3 depth.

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

Anchor timing in the dated MD/AD/PD snapshot, upcoming transitions, Sade Sati/transits, and Personal Akshaya Tritiya windows (where supplied). Use structured cross-reference tables separating exact supplied dates from strategic invitations.

## remedies-practices-pass

Build Part X, remedies and practices for {{subject_names}} at L3 depth.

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

Offer tailored, optional Vedic supports (respecting Gandanta sensitivity and Personal Akshaya Tritiya when supplied), Human Design deconditioning practices, and Gene Keys contemplation. Avoid coercive claims or guaranteed fixes, and include balance cautions where strengthening a planet could amplify tension.

## final-synthesis-pass

Build Part XI, final synthesis for {{subject_names}} at L3 depth.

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

Deliver the full closing architecture: single-sentence distillation, core lesson, what to avoid, what to pursue, structural strengths, karmic curriculum, pattern-not-fate possibilities, and one integrating practice.

## final-synthesis-pass-l1-l3

Build the L3 integrative final synthesis for {{subject_names}}.

Prior sections:
{{prior_pass}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Keep the synthesis clear, grounded, and practically usable. Anchor shadow/gift/siddhi mentions in concrete chart facts and keep every forward-looking reflection strictly possibility-framed rather than fatalistic.

## overlay-rules

Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, Arudhas (AL/A7/UL/A4), Gandanta flags, D10 Jupiter niche, 5th-lord axis, Personal Akshaya Tritiya, and dated MD/AD/PD always override narrative generalization. Declare honest-empty gaps for unsupplied fields.

Parashara -> Jaimini ordering: always build the Parashara house/graha/dasha frame before layering Jaimini Arudhas, karakas, or lineage markers.

Global safeguards: never diagnose, treat, guarantee financial or relationship outcomes, or predict lifespan, longevity, maraka mortality, or death.

L3 register discipline: full shadow/gift/siddhi permitted when grounded in supplied engine convergence; apply female-chart / gender-chart caveat when flagged.

## lessons

### 2026-07-09 — L3 Parashara-to-Jaimini lineage kundali specification
**Question:** What distinguishes L3 from L1–L2 while keeping deterministic rigor?
**Adopted:** Scale target length to 12k–16k words (17k–22k at l4_l5) and unlock Parashara -> Jaimini Arudhas (AL/A7/UL/A4), D10 Jupiter niche, 5th-lord axis, Gandanta flags, Personal Akshaya Tritiya, shallow-DK nuance, and the female-chart caveat with honest-empty reporting.
