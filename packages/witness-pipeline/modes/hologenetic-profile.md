---
# Draft of 28 Dec 2026, for the owner to revise. Built from the shape of the corpus's
# hologenetic readings (one person each) and from the fields the engines return today.
mode: hologenetic-profile
report_level: L1
subject_count:
  min: 1
  max: 1
roles:
  - subject
target_words:
  min: 3700
  max: 4700
architecture: linear
pass_plan:
  - id: opening
    title: Opening
    target_words: 300
    template: opening-pass
  - id: activation
    title: Activation Sequence
    target_words: 1300
    template: activation-pass
  - id: venus
    title: Venus Sequence
    target_words: 700
    template: venus-pass
  - id: pearl
    title: Pearl Sequence
    target_words: 500
    template: pearl-pass
  - id: frequency
    title: Shadow, Gift and Siddhi
    target_words: 900
    template: frequency-pass
  - id: invitation
    title: One Living Invitation
    target_words: 500
    template: invitation-pass
engine_overlay_weights:
  gene-keys: 1.0
  human-design: 0.9
house_overlay: []
bridge_mandates:
  - "Read a sphere only from a key the engine facts name; never fill a sphere from memory or from a typical profile"
  - "A Gene Key carries the number of its Human Design gate. The facts line 'Gene Keys spheres' gives each sphere's key and line with the activation it is read from; take every sphere from that line"
  - "The gene-keys activation_sequence pairs are the engine's raw grouping of two keys; never present a pair as one sphere"
  - "A sphere the facts list as not supplied is not read: say so once, plainly, and do not describe it"
  - "Name a key's shadow, gift and siddhi only where the facts list them: on the line 'Gene Keys sphere frequencies' where the engine supplies it, otherwise on the 'Key' lines, which cover the Sun and Earth keys. For any other key give the key and line and leave its three names out"
  - "Shadow, gift and siddhi are three frequencies of one key, not stages passed or failed; never grade or rank the subject"
  - "Strictly non-predictive: no promise of awakening, outcome or timing"
svg_topology: dyad-arc
---

## opening-pass

Open the hologenetic profile reading for {{subject_names}}.

Register: {{register}}.

Overlay: {{overlay_summary}}

Mandates:
{{bridge_mandates}}

Engine facts:
{{engine_facts}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Say what this reading covers: the spheres of the Activation, Venus and Pearl sequences that the facts line "Gene Keys spheres" gives, each one a Gene Key with the same number as a Human Design gate. Name each sphere's key, with the line where the facts give one. If the facts list spheres as not supplied, say once which sequences are therefore not read. No interpretation yet.

## activation-pass

Read the Activation Sequence for {{subject_names}}.

Prior pass:
{{prior_pass}}

Register: {{register}}.

Engine facts:
{{engine_facts}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Take the spheres in order: Life's Work (Personality Sun), Evolution (Personality Earth), Radiance (Design Sun), Purpose (Design Earth). For each, give the key and line from the facts, then say in plain words what that sphere is about for a person holding that key. Then walk the three steps between them in the same order, saying what changes from one sphere to the next.

Where the facts give no line, name the key alone and do not guess the line. Where the type, authority or profile in the facts bears on a sphere, say how in one or two sentences; do not retell the Human Design chart.

## venus-pass

Read the Venus Sequence for {{subject_names}}.

Prior pass:
{{prior_pass}}

Register: {{register}}.

Engine facts:
{{engine_facts}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Start from Purpose (Design Earth), already read, and take the spheres in order: Attraction (Design Moon), IQ (Personality Venus), EQ (Personality Mars), SQ (Design Venus), Core (Design Mars). For each, give the key and line from the "Gene Keys spheres" line, then say in plain words what that sphere asks of a person in relationship. Where one key sits in two spheres, say so.

Give no shadow, gift or siddhi for a key unless the facts list them. If the facts list these spheres as not supplied, write one sentence saying the Venus Sequence is not read because those activations are missing, and stop.

## pearl-pass

Read the Pearl Sequence for {{subject_names}}.

Prior pass:
{{prior_pass}}

Register: {{register}}.

Engine facts:
{{engine_facts}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

Take the spheres in order: Core, here called Vocation (Design Mars); Culture (Design Jupiter); Brand, the same key as Life's Work (Personality Sun); Pearl (Personality Jupiter). For each, give the key and line from the "Gene Keys spheres" line, then say in plain words what that sphere is about in work and livelihood. Core and Brand were met earlier in the reading: say what is new when each is read here.

Give no shadow, gift or siddhi for a key unless the facts list them. If the facts list these spheres as not supplied, write one sentence saying the Pearl Sequence is not read because those activations are missing, and stop.

## frequency-pass

Witness the three frequencies of each key the facts name them for.

Prior pass:
{{prior_pass}}

Register: {{register}}.

Engine facts:
{{engine_facts}}

Target ~{{target_words}} words. Pass: {{pass_id}}.

For each key whose shadow, gift and siddhi the facts list, give the three exactly as the facts name them. Where the facts carry the line "Gene Keys sphere frequencies", that is every sphere it names; otherwise it is the four Sun and Earth keys on the "Key" lines. For every other key read above, say once that its frequencies are not in the facts; do not supply them from memory.

Describe how the shadow shows in ordinary life and what the gift looks like when it is lived, both as present patterns. Name the siddhi; do not promise it.

## invitation-pass

From the spheres read, surface the single most alive invitation.

Prior pass:
{{prior_pass}}

Register: {{register}}.

Target ~{{target_words}} words. Pass: {{pass_id}}.

Offer one precise, autonomy-honoring question or small practice with which the subject can meet the Life's Work or Evolution key. No promises. No "you are a X". End with the question.

## overlay-rules

This mode reads the profile from birth only: no transits, no dasha timing and no house overlay.

Gene Keys facts lead. Human Design facts supply the activations every sphere is bound to, and type, authority and profile as context only.

When register l1_l3 keep the language simple and descriptive. l4_l5 may add one layer on how a shadow tends to feel when it is lived unconsciously.

## lessons

### 2026-12-28 — First draft from the shape of the corpus's hologenetic readings
**Question:** What is a hologenetic reading in this pipeline?
**Adopted:** A one-person mode of its own. It reads the four spheres of the Activation Sequence from the Sun and Earth activations, and leaves the Venus and Pearl sequences unread until the engine facts carry their spheres.

### 2026-12-28 — Venus and Pearl spheres bound from the Human Design activations
**Question:** Where do the Venus and Pearl spheres come from when the gene-keys engine returns four keys?
**Adopted:** From the Human Design engine's 26 activations, bound by the publisher's table of sphere, planet and side. The facts give key and line for each sphere; shadow, gift and siddhi stay limited to the keys the gene-keys engine returns. Which spheres make up each sequence follows common usage and is for the owner to confirm.

### 2026-12-28 — Sphere frequencies read from the engine's full key list
**Question:** Where do shadow, gift and siddhi for the Venus and Pearl spheres come from?
**Adopted:** From the gene-keys engine's all_activation_keys, one entry per Human Design activation, once the engine returns that field. The facts then carry one line naming the three for every sphere. With an older engine result the line is absent and only the Sun and Earth keys are named. The frequency pass keeps the word target set for four keys; that target is for the owner to revisit.
