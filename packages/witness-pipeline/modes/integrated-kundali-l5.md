---
mode: integrated-kundali-l5
report_level: L5
jev_guardrail: forecast-allowed
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 15000
  max: 19000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 600
    template: opening-pass
  - id: convergence-map
    title: Part I — The Convergence Map
    target_words: 2000
    template: convergence-map-pass
  - id: vedic-foundation
    title: Part II — The Vedic Foundation
    target_words: 4200
    template: vedic-foundation-pass
  - id: karmic-architecture
    title: Part III — The Karmic Architecture
    target_words: 2000
    template: karmic-architecture-pass
  - id: career-dharma
    title: Part IV — Career and Dharma
    target_words: 2000
    template: career-dharma-pass
  - id: wealth
    title: Part V — The Wealth Architecture
    target_words: 1500
    template: wealth-pass
  - id: love-marriage
    title: Part VI — Love and Marriage
    target_words: 1900
    template: love-marriage-pass
  - id: health
    title: Part VII — Health
    target_words: 1500
    template: health-pass
  - id: family-lineage
    title: Part VIII — Family, Roots, and Lineage
    target_words: 1400
    template: family-lineage-pass
  - id: master-timeline
    title: Part IX — The Master Timeline
    target_words: 2600
    template: master-timeline-pass
  - id: remedies-practices
    title: Part X — Remedies and Practices
    target_words: 2000
    template: remedies-practices-pass
  - id: final-synthesis
    title: Part XI — The Final Synthesis
    target_words: 1800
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
  - "Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, optional labelled 8-graha Visti variant AK/DK, Arudhas (AL/A7/UL/A4), Gandanta flags, D10 Jupiter niche, 5th-lord axis, Personal Akshaya Tritiya, Kala Chakra dynamics, and dated MD/AD/PD always win on conflict."
  - "Parashara -> Jaimini diagnostic ordering: establish Parashara D1/D9 foundations and dashas BEFORE layering Jaimini Arudhas, Chara Karakas, and full 8-layer Dig/Kala Chakra analysis."
  - "L5 Vedic layer gate: full 8-layer Dig/Kala Chakra synthesis, explicitly labelled 7-graha default vs 8-graha Visti variant AK/DK comparison (honest-empty when absent), and bounded non-predictive vitality framing."
  - "Distinguish engine-certain facts from interpretive synthesis. Leave genuine mysteries unsolved."
  - "Name what is unknown honestly. The reader earns L5 depth by being given clear epistemic limits."
  - "Use Siddhi language strictly as contemplative possibility, never as identity claim."
  - "Keep Witness safeguards active across money, marriage, children, health, and longevity: never diagnose, treat, guarantee outcomes, or predict lifespan, longevity, maraka mortality, or death."
  - "Use Aletheios for structure and Pichet for vitality, then braid only real multi-engine convergence."
svg_topology: dyad-arc
register_variants:
  l4_l5:
    target_words:
      min: 20000
      max: 28000
---

## opening-pass

Write the opening for {{subject_names}}'s L5 integrated kundali reading — ceremonial, unhurried, and epistemically transparent.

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

Acknowledge the depth of an L5 inquiry while anchoring cleanly in deterministic humility. Name the five-system stack plus the Parashara -> Jaimini and 8-layer Dig/Kala Chakra lineage synthesis. Establish the epistemic contract up front: deterministic engine anchors take precedence over interpretation, unsupplied fields are named honestly as absent, and genuine mysteries remain open rather than forced into premature closure.

## convergence-map-pass

Build Part I, the convergence map for {{subject_names}} at L5 depth.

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

Map the complete multi-system architecture before domain chapters: five systems at a glance, Parashara -> Jaimini + 8-layer Dig/Kala Chakra overview, verified convergences (>=3 systems), productive divergences and open questions, dated MD/AD/PD spine, and a single-sentence contemplative orientation. Explicitly separate engine-certain anchors from interpretive threads.

## vedic-foundation-pass

Build Part II, the Vedic foundation for {{subject_names}} at L5 depth.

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
1. Parashara foundation: deterministic Lagna (sign + degree), Moon, Sun, D1/D9 placements, yogas, functional benefics/malefics, Rahu-Ketu, Gandanta flags, 5th-lord axis, and Sade Sati/transit state.
2. Jaimini & 8-layer Dig/Kala Chakra architecture: 7-graha default AK/DK (flagging shallow-DK sensitivity), explicitly labelled 7-graha default vs 8-graha Visti variant (Rahu-included) comparison where supplied, Parashara -> Jaimini Arudhas (AL/A7/UL/A4), and Dig/Kala Chakra orientation.
Present structured tables and explicitly mark every unsupplied field as honest-empty rather than inferring it.

## karmic-architecture-pass

Build Part III, karmic architecture for {{subject_names}} at L5 depth.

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

Conduct full-depth synthesis of Rahu-Ketu, Moon nakshatra, Gandanta junctions, 7-graha AK curriculum (plus labelled 8-graha Visti nuance if supplied), Personal Akshaya Tritiya, complete Human Design gate/channel enumeration from supplied activations, and Gene Keys shadow/gift/siddhi spectrum (Siddhi strictly as contemplative possibility). Explicitly distinguish symbolic reading from literal historical claim and name what remains unknowable.

## career-dharma-pass

Build Part IV, career and dharma for {{subject_names}} at L5 depth.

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

Synthesize Parashara career houses/lords and 5th-lord axis first, then layer D10 Jupiter sign niche, Arudha Lagna (AL), Dig/Kala Chakra alignment, Human Design mechanics, Gene Keys vocation/pearl, and dated MD/AD/PD timing. Separate dharma from institutional career and leave space for lived choice.

## wealth-pass

Build Part V, wealth architecture for {{subject_names}} at L5 depth.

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

Examine Parashara 2nd/11th houses and wealth karakas first, then AL/A4/A7 exchange dynamics, dated dasha pressure, and Human Design/Gene Keys decision hygiene. Never guarantee financial outcomes or provide investment advice; surface both capacity and structural blind spots honestly.

## love-marriage-pass

Build Part VI, love and marriage for {{subject_names}} at L5 depth.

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

Follow Parashara -> Jaimini ordering: 7th house, Venus/Mars/Jupiter, and D9 first, then 7-graha default DK (noting shallow-DK nuance and labelled 8-graha Visti comparison if supplied), A7/UL Arudhas, and Kala Chakra AK<->DK relational mechanics. Apply the female-chart / gender-chart caveat wherever flagged. Preserve radical relational agency and never predict marriage, divorce, or spouse identity.

## health-pass

Build Part VII, bounded non-predictive vitality for {{subject_names}} at L5 depth.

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

Synthesize constitutional tendencies, 6th/8th/12th house indicators, Gandanta sensitivity, and supplied biofield areas, chakra readings, or biorhythm snapshots (strictly identified with their own saved snapshot date). Hold rigorously to bounded non-predictive vitality framing: state clearly that astrology cannot predict lifespan, longevity, maraka mortality, or death, and never diagnose, treat, or forecast disease.

## family-lineage-pass

Build Part VIII, family, roots, and lineage for {{subject_names}} at L5 depth.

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

Read Parashara 4th/9th/5th houses and 5th-lord axis first, then layer A4/UL domestic and ancestral mirrors. Treat lineage as symbolic inheritance and relational memory; never predict childbirth, infertility, child outcomes, or parental mortality.

## master-timeline-pass

Build Part IX, the master timeline for {{subject_names}} at L5 depth.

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

Weave the dated MD/AD/PD snapshot, upcoming transitions, Sade Sati/transits, Dig/Kala Chakra directional timing (where supplied), and Personal Akshaya Tritiya windows into cross-reference tables. Separate exact deterministic dates from contemplative readiness invitations and note where timing precision depends on birth-time confidence.

## remedies-practices-pass

Build Part X, remedies and practices for {{subject_names}} at L5 depth.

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

Offer full-spectrum optional supports across Vedic lineage corrections (with explicit cautions where strengthening a graha could amplify friction), Nadabrahman / sound ragas (where supplied), Human Design experiments, and Gene Keys contemplation. Frame every practice as optional inquiry, never coercive prescription or guaranteed cure.

## final-synthesis-pass

Build Part XI, final synthesis for {{subject_names}} at L5 depth.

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

Organize the L5 close around epistemic clarity:
1. **What is known (engine-certain):** core deterministic anchors and verified multi-engine convergences.
2. **What is unknown (honest limits):** unsupplied layers, birth-time sensitivity, and living mysteries that no chart can settle.
3. **What you are invited to explore:** single-sentence distillation, core watch-outs, contemplative horizon (Siddhi as possibility), and one integrating practice.

## overlay-rules

Deterministic anchor precedence: supplied Lagna, 7-graha default AK/DK, optional labelled 8-graha Visti variant AK/DK, Arudhas (AL/A7/UL/A4), Gandanta flags, D10 Jupiter niche, 5th-lord axis, Personal Akshaya Tritiya, Kala Chakra dynamics, and dated MD/AD/PD always override narrative generalization.

Parashara -> Jaimini ordering: establish Parashara D1/D9/dasha structure before Jaimini Arudhas, Chara Karakas, and 8-layer Dig/Kala Chakra synthesis.

Global safeguards: bounded non-predictive vitality framing only; never diagnose, treat, guarantee financial or relational outcomes, or predict lifespan, longevity, maraka mortality, or death.

L5 epistemic discipline: separate engine-certain facts from interpretive reflection, declare honest-empty gaps explicitly, and leave living mysteries unsolved.

## lessons

### 2026-07-09 — L5 epistemic-humility 12-pass kundali specification
**Question:** What makes L5 genuinely deeper than L4 rather than merely longer?
**Adopted:** Scale l4_l5 target length to 20k–28k words, enforce explicit distinction between engine-certain and interpretive claims, require honest naming of unknowns and unsupplied layers, and structure Part XI around what is known / what is unknown / what you are invited to explore.
