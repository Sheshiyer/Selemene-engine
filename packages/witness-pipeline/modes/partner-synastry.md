---
mode: partner-synastry
report_level: L2
subject_count:
  min: 2
  max: 2
roles:
  - partner
  - partner
target_words:
  min: 3200
  max: 5000
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 300
    template: opening-template
  - id: structural-compatibility
    title: Structural Compatibility (Aletheios)
    target_words: 1100
    template: structural-template
  - id: energetic-dance
    title: Energetic Dance (Pichet)
    target_words: 1100
    template: energetic-template
  - id: synthesis
    title: Synthesis
    target_words: 700
    template: synthesis-template
engine_overlay_weights:
  human-design: 1.0
  gene-keys: 0.9
  numerology: 0.7
  vimshottari: 0.8
  panchanga: 0.8
house_overlay: [1, 4, 5, 7, 8, 10, 11]
bridge_mandates:
  - "Deterministic partner anchors always override conflicting narrative: each partner's supplied deterministic Lagna, 7-graha default AK/DK, Arudhas (AL/A7/UL/A4), Human Design bodygraph, and dated MD/AD/PD govern over narrative generalization on conflict."
  - "Parashara -> Jaimini diagnostic ordering: establish each partner's Parashara foundation (Lagna, Moon nakshatra, 7th-house indicators, and current dasha) BEFORE layering Jaimini AK/DK, cross-chart Arudha locks (AL/A7/UL/A4), and Kala Chakra AK<->DK asymmetry."
  - "Name Kala Chakra AK<->DK asymmetry and cross-chart Arudha locks (AL/A7/UL/A4) only from supplied chart facts; declare honest-empty gaps when not supplied."
  - "Apply the female-chart / gender-chart caveat whenever supplied so traditional partner karakas are weighed with nuance and without rigid gender stereotypes."
  - "Zero raw birth data: never echo raw birth dates, birth times, coordinates, or personal contact identifiers in the narrative; cite only derived chart anchors and saved calculation snapshot dates."
  - "Use only the relationship type the caller declared; never assume marriage, romance, or a future."
  - "Compare two fields; do not rank or score the partners against each other. Name growth edges as present tensions, not as outcomes."
  - "Consciousness level 2 minimum; level 3 and above may name shadow/gift dynamics. Never predict marriage, divorce, lifespan, mortality, or medical diagnoses."
svg_topology: dyad-arc
relationship_types:
  - unmarried-partners
  - married-partners
  - custom
---

## opening-template
# {{relationship_header}}

Subjects: {{subject_roles}}

Mapping goal: {{mapping_goal}}

Register: {{register}}.

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Chart facts (both partners):
{{engine_facts}}

Chart data (both partners):
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Write a grounded comparative opening witnessing both fields as present patterns. State clearly that deterministic partner anchors always override conflicting narrative, that Parashara foundations precede Jaimini overlays, and that zero raw birth data appears in the text. Do not assume romance beyond the declared relationship type and make no forecasts.

## structural-template
Aletheios pillar for {{subject_names}} ({{subject_roles}}).

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Chart facts (both partners):
{{engine_facts}}

Chart data (both partners):
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Follow Parashara -> Jaimini diagnostic ordering strictly before cross-system braiding:
1. Establish each partner's deterministic Parashara anchors (Lagna, Moon nakshatra, key placements where supplied) and Human Design bodygraph (types, authorities, definition, defined centres, shared or bridged channels), Gene Keys activation sequences, and numerology codes.
2. Layer Jaimini comparative structure ONLY from supplied facts: 7-graha default AK/DK (noting shallow-DK flags and any female-chart / gender-chart caveat), Kala Chakra AK<->DK asymmetry (naming who carries AK and who carries DK and the directional dynamic without ranking), and cross-chart Arudha locks (AL/A7/UL/A4).
Name what is shared, what is complementary, and what is absent (honest-empty). Zero raw birth data. Stay strictly descriptive.

## energetic-template
Pichet pillar for {{subject_names}} ({{subject_roles}}).

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Chart facts (both partners):
{{engine_facts}}

Chart data (both partners):
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Witness how the two fields move together right now: authority styles in decision moments, sacral or emotional timing, relational resonance across Kala Chakra AK<->DK asymmetry and cross-chart Arudhas (where supplied), and the dated Vimshottari MD/AD/PD periods of each partner side by side. Describe the energetic dance as present weather; no forecasts, no relationship outcome predictions, no mortality or medical claims, and zero raw birth data.

## synthesis-template
Synthesis for {{subject_names}} ({{subject_roles}}).

Register: {{register}}.

Prior context:
{{prior_pass}}

Overlay:
{{overlay_summary}}

Mandates:
{{bridge_mandates}}

Chart facts (both partners):
{{engine_facts}}

Chart data (both partners):
{{engine_results}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Braid the Aletheios structural observations and Pichet energetic observations while keeping both partners' deterministic anchors intact (deterministic partner anchors always override conflicting narrative). Name present tensions—including any Kala Chakra AK<->DK asymmetry or Arudha divergence—as workable growth edges without ranking either partner. End with one open question. No prescriptions, no outcomes, no soulmate claims, and zero raw birth data.

## overlay-rules

Deterministic partner anchors always override conflicting narrative: each partner's supplied deterministic Lagna, 7-graha default AK/DK, Arudhas (AL/A7/UL/A4), Human Design activations, and dated MD/AD/PD govern over any generated narrative on conflict.

Parashara -> Jaimini ordering: establish both partners' Parashara foundations before layering Jaimini AK/DK, Kala Chakra AK<->DK asymmetry, and cross-chart Arudha locks. Apply the female-chart / gender-chart caveat when flagged.

Privacy and safeguards: zero raw birth data (no birth dates, birth times, or coordinates); never predict marriage, divorce, relationship duration, lifespan, mortality, or medical diagnoses.

## lessons
### 2026-09-27 — Migrated from the legacy mode_id frontmatter to the mode-doc schema
**Question:** The original document declared engines, a register band and a consciousness gate but no pass plan, so `parseModeDoc` rejected it. What is the minimal faithful migration?
**Adopted:** Express the five-engine selection (Human Design, Gene Keys, Numerology, Vimshottari, Panchanga) as overlay weights, model the Aletheios/Pichet/synthesis flow as three passes after an opening, carry the level-2 gate as a bridge mandate, and let the caller's relationship context decide the framing.
