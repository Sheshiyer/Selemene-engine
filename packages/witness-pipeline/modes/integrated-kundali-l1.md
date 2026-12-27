---
mode: integrated-kundali-l1
report_level: L1
jev_guardrail: forecast-allowed
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 8000
  max: 12000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 350
    template: opening-pass
  - id: convergence-map
    title: Part I — The Convergence Map
    target_words: 950
    template: convergence-map-pass
  - id: vedic-foundation
    title: Part II — The Vedic Foundation
    target_words: 1900
    template: vedic-foundation-pass
  - id: karmic-architecture
    title: Part III — The Karmic Architecture
    target_words: 850
    template: karmic-architecture-pass
  - id: career-dharma
    title: Part IV — Career and Dharma
    target_words: 950
    template: career-dharma-pass
  - id: wealth
    title: Part V — The Wealth Architecture
    target_words: 750
    template: wealth-pass
  - id: love-marriage
    title: Part VI — Love and Marriage
    target_words: 850
    template: love-marriage-pass
  - id: health
    title: Part VII — Health
    target_words: 700
    template: health-pass
  - id: family-lineage
    title: Part VIII — Family, Roots, and Lineage
    target_words: 650
    template: family-lineage-pass
  - id: master-timeline
    title: Part IX — The Master Timeline
    target_words: 1100
    template: master-timeline-pass
  - id: remedies-practices
    title: Part X — Remedies and Practices
    target_words: 800
    template: remedies-practices-pass
  - id: final-synthesis
    title: Part XI — The Final Synthesis
    target_words: 750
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
  - "Parashara -> Jaimini diagnostic ordering: establish Parashara D1/D9 Lagna, Moon, houses, and dashas before introducing basic 7-graha AK/DK."
  - "Use plain language throughout. Define Vedic, Human Design, and Gene Keys terms briefly on first use."
  - "L1 Vedic layer gate: focus on plain-language Lagna, Moon nakshatra, current MD/AD/PD, and basic 7-graha AK/DK; keep advanced Arudha/D10/8-graha technicalities out of this level."
  - "Soften shadow/siddhi terminology into accessible developmental themes and unconscious patterns."
  - "Keep Witness safeguards active across money, marriage, children, health, and longevity: never predict lifespan, death, disease, or guaranteed outcomes."
  - "Cite only facts present in the supplied engine facts and engine results; name unsupplied fields honestly rather than inventing them."
svg_topology: dyad-arc
register_variants:
  l1_l3:
    target_words:
      min: 8000
      max: 12000
    overrides:
      - pass_id: final-synthesis
        template: final-synthesis-pass-l1-l3
  l4_l5:
    target_words:
      min: 14000
      max: 18000
---

## opening-pass

Write the opening for {{subject_names}}'s L1 integrated kundali reading — a welcoming, accessible entry point.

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

Use warm, plain language. Introduce the core systems (Vedic astrology, Human Design, Gene Keys, Vimshottari timing, and transits) in everyday terms before using specialized vocabulary, defining terms like Lagna, nakshatra, dasha, and gate on first use. State clearly that deterministic engine anchors govern the reading and that interpretation is reflective pattern-observation rather than fate or prediction.

## convergence-map-pass

Build Part I, the convergence map for {{subject_names}} at L1 clarity.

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

Create a clear top-level map before exploring life areas: five systems at a glance in plain terms, primary convergence grounded in at least three supplied systems, noticeable contrasts, current timing spine (MD/AD/PD), and a single-sentence orientation. Follow Parashara -> Jaimini ordering and never invent missing data.

## vedic-foundation-pass

Build Part II, the Vedic foundation for {{subject_names}} at L1 depth.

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

Follow Parashara -> Jaimini diagnostic ordering strictly. Start with the Parashara foundation: deterministic Lagna (sign and degree where supplied), Moon sign and nakshatra, Sun, major planetary placements, and current Sade Sati or transit context. Then introduce only basic 7-graha default Atmakaraka (AK) and Darakaraka (DK) in plain language (explaining each briefly). If a field is not supplied, note that honestly and omit inference.

## karmic-architecture-pass

Build Part III, karmic architecture for {{subject_names}} at L1 depth.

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

Begin by naming the Moon nakshatra, basic 7-graha AK theme (where supplied), Rahu-Ketu axis, and active Gene Keys or Human Design channels from the engines. Use "unconscious patterns" and "developmental themes" rather than heavy shadow or siddhi jargon. Always pair a growth edge with the practical capacity it invites.

## career-dharma-pass

Build Part IV, career and dharma for {{subject_names}} at L1 depth.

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

Synthesize Vedic career houses and lords (where supplied), Human Design type/authority/profile, Gene Keys work themes, and current MD/AD/PD timing in everyday language. Offer directional work environments and style patterns, never fixed job prescriptions.

## wealth-pass

Build Part V, wealth architecture for {{subject_names}} at L1 depth.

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

Read 2nd/11th house indicators, resource themes, current dasha pacing, and Human Design decision authority in plain language. Never guarantee wealth, gains, inheritance, or financial outcomes, and give no investment advice. Frame money as rhythm, stewardship, and decision clarity.

## love-marriage-pass

Build Part VI, love and marriage for {{subject_names}} at L1 depth.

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

Start with Parashara 7th-house and Venus/Mars/Jupiter indicators (where supplied), then layer basic 7-graha Darakaraka (DK) meaning in accessible language alongside Human Design relational authority. Never predict marriage, divorce, or spouse identity; frame timing strictly as relational weather and readiness.

## health-pass

Build Part VII, health and vitality tendencies for {{subject_names}} at L1 depth.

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

Speak strictly of everyday vitality tendencies, energy pacing, stress load, and recovery habits grounded in supplied chart and biofield indicators. Never diagnose, prescribe treatment, forecast illness, or make any claim about lifespan, longevity, or death.

## family-lineage-pass

Build Part VIII, family, roots, and lineage for {{subject_names}} at L1 depth.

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

Read roots, home atmosphere, and relational inheritance in gentle, observable terms from supplied 4th/9th/2nd-house and Moon indicators. Never predict childbirth, infertility, child outcomes, or parental mortality.

## master-timeline-pass

Build Part IX, the master timeline for {{subject_names}} at L1 depth.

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

Present the dated Vimshottari Mahadasha / Antardasha / Pratyantardasha (MD/AD/PD) snapshot and upcoming transitions in plain language with a clear timeline summary. Distinguish exact supplied dates from reflective themes, framing periods as seasonal weather and invitations rather than guaranteed events.

## remedies-practices-pass

Build Part X, remedies and practices for {{subject_names}} at L1 depth.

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

Offer 3–5 gentle, optional everyday practices drawn from supplied Vedic, Human Design, and Gene Keys anchors. Use inviting phrasing ("you might explore", "some people find helpful"). Keep each suggestion brief and non-coercive, with zero guaranteed remedies or ritual mandates.

## final-synthesis-pass

Build Part XI, final synthesis for {{subject_names}} at L1 depth.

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

Close warmly with a single-sentence orientation, primary strength, practical watch-out, grounded possibility framing (never fate), and one simple integrating practice.

## final-synthesis-pass-l1-l3

Build the L1 accessible final synthesis for {{subject_names}}.

Prior sections:
{{prior_pass}}

Engine facts:
{{engine_facts}}

Engine results:
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Keep the close warm, jargon-free, and encouraging. Avoid siddhi or fatalistic vocabulary. Summarize three concrete takeaways and one gentle everyday experiment.

## overlay-rules

Deterministic anchor precedence: supplied Lagna, Moon nakshatra, dated MD/AD/PD, and 7-graha default AK/DK always take precedence over narrative generalization. Never invent unsupplied placements.

Parashara -> Jaimini ordering: always state Parashara Lagna, Moon, and dasha foundations before layering basic 7-graha AK/DK.

Global safeguards: never diagnose, treat, guarantee financial or relationship outcomes, or predict lifespan, longevity, or death.

L1 register discipline: plain language, brief definitions on first use, developmental pattern framing instead of heavy shadow/siddhi jargon.

## lessons

### 2026-07-09 — L1 accessible 12-pass kundali specification
**Question:** How should L1 preserve the 12-pass spine without overwhelming first-time readers?
**Adopted:** Retain all 12 canonical pass IDs with an 8k–12k word target, plain-language definitions, basic Lagna/Moon/MD-AD-PD/7-graha AK-DK gating, and gentle optional practices.
