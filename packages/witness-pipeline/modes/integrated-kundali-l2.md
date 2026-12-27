---
mode: integrated-kundali-l2
report_level: L2
jev_guardrail: forecast-allowed
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 10000
  max: 14000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 400
    template: opening-pass
  - id: convergence-map
    title: Part I — The Convergence Map
    target_words: 1150
    template: convergence-map-pass
  - id: vedic-foundation
    title: Part II — The Vedic Foundation
    target_words: 2300
    template: vedic-foundation-pass
  - id: karmic-architecture
    title: Part III — The Karmic Architecture
    target_words: 1050
    template: karmic-architecture-pass
  - id: career-dharma
    title: Part IV — Career and Dharma
    target_words: 1150
    template: career-dharma-pass
  - id: wealth
    title: Part V — The Wealth Architecture
    target_words: 900
    template: wealth-pass
  - id: love-marriage
    title: Part VI — Love and Marriage
    target_words: 1050
    template: love-marriage-pass
  - id: health
    title: Part VII — Health
    target_words: 850
    template: health-pass
  - id: family-lineage
    title: Part VIII — Family, Roots, and Lineage
    target_words: 800
    template: family-lineage-pass
  - id: master-timeline
    title: Part IX — The Master Timeline
    target_words: 1400
    template: master-timeline-pass
  - id: remedies-practices
    title: Part X — Remedies and Practices
    target_words: 1050
    template: remedies-practices-pass
  - id: final-synthesis
    title: Part XI — The Final Synthesis
    target_words: 900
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
  - "Deterministic anchor precedence: supplied Lagna, Moon nakshatra, dated MD/AD/PD, and 7-graha default AK/DK always win over generated narrative on conflict."
  - "Parashara -> Jaimini diagnostic ordering: establish Parashara D1/D9 Lagna, Moon, planetary placements, and dashas before introducing basic 7-graha AK/DK."
  - "L2 Vedic layer gate: stay centered on plain-language Lagna, Moon nakshatra, MD/AD/PD timing, and basic 7-graha AK/DK without overloading with advanced Arudha or 8-graha technicalities."
  - "Frame shadow dynamics as recurring pattern and creative tension, never as pathology; avoid Siddhi language at L2."
  - "Keep Witness safeguards active across money, marriage, children, health, and longevity: never predict lifespan, death, disease, or guaranteed outcomes."
  - "Use Aletheios for structure and Pichet for vitality, braiding only real multi-engine convergence."
  - "Cite only facts present in the supplied engine facts and engine results; name missing fields honestly."
svg_topology: dyad-arc
register_variants:
  l1_l3:
    target_words:
      min: 10000
      max: 14000
    overrides:
      - pass_id: final-synthesis
        template: final-synthesis-pass-l1-l3
  l4_l5:
    target_words:
      min: 16000
      max: 20000
---

## opening-pass

Write the opening for {{subject_names}}'s L2 integrated kundali reading — clear, grounded, and pattern-focused.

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

Introduce the five-system stack (Vedic astrology, Human Design, Gene Keys, Vimshottari timing, and transits) clearly. Explain that deterministic chart anchors come first and that recurring tensions are framed as workable patterns rather than flaws or fate. Do not make predictions in the opening.

## convergence-map-pass

Build Part I, the convergence map for {{subject_names}} at L2 depth.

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

Build the top-level map before interpreting life domains: five systems at a glance, master convergence backed by at least three supplied systems, creative tension/divergence, dated MD/AD/PD timing spine, and a single-sentence summary. Preserve Parashara -> Jaimini ordering.

## vedic-foundation-pass

Build Part II, the Vedic foundation for {{subject_names}} at L2 depth.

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

Follow Parashara -> Jaimini diagnostic ordering. Present Parashara D1/D9 foundations first: deterministic Lagna (sign + degree), Moon sign and nakshatra, Sun, planetary placements, functional dynamics, Rahu-Ketu, and Sade Sati/transit context where supplied. Then layer basic 7-graha default AK/DK clearly in plain language (noting shallow-DK nuance only if explicitly flagged). Do not invent missing chart data.

## karmic-architecture-pass

Build Part III, karmic architecture for {{subject_names}} at L2 depth.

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

Read Rahu-Ketu, Moon nakshatra, basic 7-graha AK curriculum, and active Gene Keys / Human Design dynamics. Shadow dynamics may be named explicitly as workable tension and protective habit, never as pathology or fixed identity. Omit Siddhi terminology at L2.

## career-dharma-pass

Build Part IV, career and dharma for {{subject_names}} at L2 depth.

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

Synthesize Vedic career houses/lords, Human Design strategy/authority/channels, Gene Keys vocation patterns, and current MD/AD/PD timing. Highlight constructive tension between outer career roles and inner dharma without prescribing a single job title.

## wealth-pass

Build Part V, wealth architecture for {{subject_names}} at L2 depth.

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

Examine 2nd/11th house indicators, resource karakas, dasha pacing, and Human Design/Gene Keys decision habits. Never guarantee gains, wealth expansion, inheritance, or outcomes, and offer no financial advice. Frame financial themes as capacity, friction points, and decision hygiene.

## love-marriage-pass

Build Part VI, love and marriage for {{subject_names}} at L2 depth.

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

Establish Parashara 7th-house, Venus/Mars/Jupiter, and D9 indicators first, then layer basic 7-graha DK meaning and Human Design relational mechanics. Surface relational tension patterns honestly while preserving agency and never predicting marriage, divorce, or spouse identity.

## health-pass

Build Part VII, health and vitality for {{subject_names}} at L2 depth.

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

Read constitutional tendencies, 6th/8th/12th house load indicators, biofield/vitality context where supplied, and somatic regulation patterns. Never diagnose, prescribe treatment, forecast disease, or make any claim about lifespan, longevity, or death.

## family-lineage-pass

Build Part VIII, family, roots, and lineage for {{subject_names}} at L2 depth.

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

Explore roots, relational inheritance, and domestic patterns from supplied house and karaka indicators. Name inherited tensions without fatalism. Never predict childbirth, infertility, child outcomes, or parental death.

## master-timeline-pass

Build Part IX, the master timeline for {{subject_names}} at L2 depth.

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

Anchor timing in the dated MD/AD/PD snapshot, upcoming transitions, and Sade Sati/transit overlays. Present a crisp period table distinguishing exact deterministic dates from reflective tendencies and readiness themes.

## remedies-practices-pass

Build Part X, remedies and practices for {{subject_names}} at L2 depth.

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

Offer grounded, optional Vedic, Human Design, and Gene Keys practices matched to the recurring tensions surfaced in earlier passes. Avoid coercive prescriptions or guaranteed outcomes; include brief balance cautions where appropriate.

## final-synthesis-pass

Build Part XI, final synthesis for {{subject_names}} at L2 depth.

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

Close with a single-sentence reading, core tension to work with, what to avoid, what to cultivate, grounded pattern-not-fate possibilities, and one integrating practice.

## final-synthesis-pass-l1-l3

Build the L2 pattern-focused final synthesis for {{subject_names}}.

Prior sections:
{{prior_pass}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Use clear, observable pattern language. Frame shadow tensions constructively and omit Siddhi language. End with one grounded integrating practice and an autonomy-preserving possibility statement.

## overlay-rules

Deterministic anchor precedence: supplied Lagna, Moon nakshatra, dated MD/AD/PD, and 7-graha default AK/DK always take precedence over generated narrative. Never invent missing placements.

Parashara -> Jaimini ordering: establish Parashara foundations before basic 7-graha AK/DK overlays.

Global safeguards: never diagnose, treat, guarantee outcomes, or predict lifespan, longevity, or death.

L2 register discipline: shadow dynamics framed as workable tension (never pathology); no Siddhi framing.

## lessons

### 2026-07-09 — L2 pattern-and-tension 12-pass kundali specification
**Question:** How does L2 step up from L1 while staying approachable?
**Adopted:** Scale target length to 10k–14k words, introduce shadow dynamics strictly as pattern-not-pathology (without Siddhi jargon), and maintain plain-language Lagna/Moon/MD-AD-PD/basic 7-graha AK-DK gating.
