---
name: selemene-lens
description: Write a Selemene reading yourself from facts fetched from the hosted Selemene API. Covers the integrated kundali at depths L0 to L5 for one person and the partner synastry for two, written pass by pass from the repository's mode documents with the witness voice and guardrails. Use when someone asks this agent for a Selemene, Noesis or Tryambakam reading, kundali report or synastry.
---

# Selemene lens pack

The hosted Selemene API calculates. You write. This pack gives you the facts step, the mode documents that
set each reading's structure, and the voice and guardrail rules the repository's own pipeline enforces.
Every chart fact in the reading must come from the fetched facts. You never calculate or recall a
placement yourself.

Files marked generated come from `plugins/selemene-engine/scripts/build-lens-pack.py` in the Selemene
repository. Do not edit them, or the regions of this file between `generated` markers, by hand.

## When to use it

- One person wants an integrated kundali reading. Depths L0 to L5 are separate mode documents.
- Two people want a partner synastry reading.

Do not use it to look up one value or run one engine with no written reading. The `selemene-bridge` skill
and the connector's `selemene-reading` skill cover discovery and single calculations. Do not use it for
medical, legal or financial advice, or to predict events.

## Layers

| Layer | In this pack |
|---|---|
| 1. Individual lenses | The single-engine lenses. The facts step can fetch any one engine by id (`--engines`), and the ids come from the code registry listed under "Engines". The pack has no per-engine writing mode: for one lens, present the returned values and the engine's own witness prompt under the voice rules below. |
| 2. Eastern and Western cosmology integrated | Not built. |
| 3. Mirror to actions and workflows | Not built. |
| 4. Nested depth | The report levels L1 to L5: `modes/integrated-kundali-l1.md` to `modes/integrated-kundali-l5.md`. L0 is the baseline document. |

## Before you fetch anything

1. **Say what a calculation does to the account.** Each engine calculation saves the inputs and the result
   as a reading on the Selemene account that owns the key, logs usage, fills the account profile from the
   birth details the first time, and adds experience that can raise the account's level. Tell the person and
   get a clear yes before the first request. Do not promise deletion or a private mode.
2. **Use only the details the person gave.** Never guess a birth time, place, coordinates or time zone. If
   there is no birth time, say what that costs (step 1 below) and carry on only if they agree.
3. **Never handle the key in the open.** The key is read from the environment. Do not ask anyone to paste
   it into the chat, do not print it, do not write it to a file.
4. **Keep birth details and the facts file out of any repository** and out of anything you publish.
5. **Do not repeat a request after a timeout or an unclear answer.** A second calculation is saved again.

## Step 1. Fetch the facts

With this folder, from the folder's root:

```bash
python3 scripts/fetch_facts.py --birth birth.json --mode integrated-kundali-l3 --dry-run
python3 scripts/fetch_facts.py --birth birth.json --mode integrated-kundali-l3 --out facts.json
```

- `--dry-run` prints every request and sends nothing. Run it first and show the person what will be sent.
- The key is read from `SELEMENE_API_KEY` (or `NOESIS_API_KEY`, the name the SDKs and the Hermes bridge
  use). The address is `SELEMENE_URL` (or `NOESIS_BASE_URL`), with the hosted API as the default.
- `birth.json` is `{"birth_data": {...}}` with `date` (YYYY-MM-DD), `latitude`, `longitude`, `timezone` (an
  IANA name), and optionally `name` and `time` (HH:MM). No other field is accepted.
- For a synastry pass `--birth` twice and `--mode partner-synastry`. Add `--chart-gender` (once per
  person, in the same order) only if the person stated it.
- The script calls the engines the chosen mode weights, then `POST /api/v1/charts/vedic` for the D1 and D9
  chart, then `POST /api/v1/charts/vedic-lineage` with the sidereal longitudes taken from that chart. The
  lineage request carries derived longitudes only.
- No birth time: the chart route needs one, so the chart and the lineage layer are recorded as not
  computed, and the engines that assume a time say so in their own result.

`facts.json` holds each response exactly as the API returned it, under `subjects[].engines`,
`subjects[].vedic_chart` and `vedic_lineage`. Anything that failed is recorded as `_not_computed` with the
status and the API's message. `disclosures` lists every field in those responses that marks a value as a
fallback, an assumption, a saved or cached copy, or not computed. Step 4 uses it.

Without the folder, send the same requests by hand:

<!-- generated:curl:start -->
```bash
# birth.json holds only the person's own details, for example (made-up placeholder values):
#   {"birth_data": {"name": "Example Person", "date": "2000-01-01", "time": "12:00",
#                   "latitude": 0.0, "longitude": 0.0, "timezone": "UTC"}}
# SELEMENE_API_KEY must already be set in the environment. Never type the key into a chat or a file.
SELEMENE_URL="${SELEMENE_URL:-https://selemene.tryambakam.space}"

for engine in panchanga vimshottari human-design gene-keys transits numerology; do
  curl -sS -X POST "$SELEMENE_URL/api/v1/engines/$engine/calculate" \
    -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \
    --data @birth.json -o "facts-$engine.json"
done

# The Vedic chart supplies the derived longitudes the lineage route needs. It requires a birth time.
curl -sS -X POST "$SELEMENE_URL/api/v1/charts/vedic" \
  -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \
  --data @birth.json -o facts-vedic-chart.json

# lineage.json carries derived longitudes only, never birth data. Shape (placeholder numbers):
#   {"subjects": [{"id": "subject-1", "chart": {"lagna": 0.0, "positions": {"sun": 0.0, "moon": 0.0, "mars": 0.0, "mercury": 0.0, "jupiter": 0.0, "venus": 0.0, "saturn": 0.0, "rahu": 0.0, "ketu": 0.0}}}]}
# lagna is d1.special_points.lagna; each position is that graha's d1.planets[].longitude.
jq '{subjects: [{id: "subject-1", chart: {lagna: .d1.special_points.lagna,
     positions: (.d1.planets | map({(.name | ascii_downcase): .longitude}) | add)}}]}' \
  facts-vedic-chart.json > lineage.json

curl -sS -X POST "$SELEMENE_URL/api/v1/charts/vedic-lineage" \
  -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \
  --data @lineage.json -o facts-vedic-lineage.json
```
<!-- generated:curl:end -->

### Engines

<!-- generated:engines:start -->
- Integrated kundali, L0 to L5 (6 engines, with the weight each document gives): `panchanga` 1.0, `vimshottari` 1.0, `human-design` 0.9, `gene-keys` 0.85, `transits` 0.8, `numerology` 0.35.
- Partner synastry (5 engines, fetched for each person): `human-design` 1.0, `gene-keys` 0.9, `numerology` 0.7, `vimshottari` 0.8, `panchanga` 0.8.
- Every engine id in the code registry (19), read from `SUPPORTED_ENGINE_IDS` in `crates/noesis-orchestrator/src/lib.rs`: `biofield`, `biofield-capture`, `biorhythm`, `enneagram`, `face-reading`, `financial-biosensor`, `gene-keys`, `human-design`, `i-ching`, `nadabrahman`, `numerology`, `panchanga`, `raaga`, `sacred-geometry`, `sigil-forge`, `tarot`, `transits`, `vedic-clock`, `vimshottari`.
<!-- generated:engines:end -->

The registry on `main` is the constant named above. A dedicated engine registry file is proposed in a
draft pull request and is not merged, so it is not read here.

## Step 2. Pick a depth

<!-- generated:depths:start -->
| Depth | Mode document | People | Words for the whole reading (by register band where it differs) | Passes | Voice policy |
|---|---|---|---|---|---|
| L0 | `modes/integrated-kundali-l0.md` | 1 | 15,000 to 21,000 (l1_l3: 13,000 to 17,000; l4_l5: 17,000 to 23,000) | 12 | forecast-allowed |
| L1 | `modes/integrated-kundali-l1.md` | 1 | 8,000 to 12,000 | 12 | forecast-allowed |
| L2 | `modes/integrated-kundali-l2.md` | 1 | 10,000 to 14,000 | 12 | forecast-allowed |
| L3 | `modes/integrated-kundali-l3.md` | 1 | 12,000 to 16,000 (l4_l5: 17,000 to 22,000) | 12 | forecast-allowed |
| L4 | `modes/integrated-kundali-l4.md` | 1 | 14,000 to 18,000 (l4_l5: 18,000 to 24,000) | 12 | forecast-allowed |
| L5 | `modes/integrated-kundali-l5.md` | 1 | 20,000 to 28,000 | 12 | forecast-allowed |
| Synastry (L2) | `modes/partner-synastry.md` | 2 | 3,200 to 5,000 | 4 | descriptive |

Register overrides declared by these documents:
- register `l1_l3`, pass `final-synthesis`: use the section `## final-synthesis-pass-l1-l3` (L0, L1, L2, L3).
<!-- generated:depths:end -->

- Ask which depth the person wants if they have not said. Tell them the length first: the shortest
  integrated kundali is L1. This pack has no shorter single-person mode.
- The register band is separate from the document. The pipeline maps a reader level of 0 to 3 to `l1_l3`
  and 4 or 5 to `l4_l5`. Ask for the level if it matters to the person. If they have no preference, this
  pack's default is the level of the chosen document, and for L0 the `consciousness_level` the API
  returned in the engine responses.
- For a synastry, ask for the relationship type (one of the document's `relationship_types`) and what the
  two people want mapped. Use only the type they declare.

## Step 3. Write pass by pass

Open the chosen mode document. Its frontmatter is the plan; each `## <name>` section is a pass template
or a rule set. Never write the reading in one go.

For each entry of `pass_plan`, in order:

1. Take the section named by the pass's `template`. If the frontmatter's `register_variants` for your
   register band lists an override for this pass id, take that section instead.
2. Fill the slots. They are instructions to you, not text to print:

   | Slot | What goes in |
   |---|---|
   | `{{subject_names}}` | The name or names the person gave, joined with commas. |
   | `{{subject_roles}}` | Each name with its role from `roles`, for example `Name (partner)`. |
   | `{{relationship_header}}` | The roles joined with hyphens, the declared relationship type, then "non-predictive pattern witness". |
   | `{{mapping_goal}}` | What the two people asked to have mapped, in their words. |
   | `{{register}}` | `l1_l3` or `l4_l5` from step 2. |
   | `{{prior_pass}}` | The last 4,000 characters or so of the reading so far. Empty for the first pass. |
   | `{{overlay_summary}}` | `Engine weights:` the `engine_overlay_weights` pairs, then `Houses:` the `house_overlay` list. |
   | `{{bridge_mandates}}` | Every `bridge_mandates` entry as a bullet. They bind every pass, including templates that do not show this slot. |
   | `{{engine_facts}}` | A short list, per person, of the load-bearing facts you read from `facts.json`, each with the system that supplied it. Write "not supplied" for any layer the facts do not contain. |
   | `{{engine_results}}` | The `result` of each engine in `facts.json`, the chart and the lineage profile, per person. |
   | `{{target_words}}`, `{{pass_id}}` | The pass's `target_words` and `id`. Aim for 90% to 100% of the target. |
   | `{{lessons_summary}}` | The last five entries under `## lessons`. They apply to every pass, including templates that do not show this slot. |

3. Apply the voice policy named by `jev_guardrail` in the frontmatter (`descriptive` if the document names
   none), the three disciplines, and the document's `## overlay-rules` section. All are under "Voice" and
   "Guardrails" below.
4. Write the pass under the heading `## <pass title>`, using the pass's `title` exactly. Do not add a word
   count, an "end of pass" line or a note about checks.
5. Weight the systems as `engine_overlay_weights` says. Name a convergence only when the facts from the
   systems the template asks for really agree.

## Step 4. State what was not really computed

Read `disclosures` in `facts.json` (or, by hand, look for `fallback_used`, `cached`, `birth_time_assumed`,
`assumed_birth_time`, `is_mock_data`, `computation_mode` and any error body). Each entry has a `state`:

- `disclose`: the value is a fallback, an assumption, a saved copy or was not computed. Say so in the
  reading.
- `review`: the field carries detail, such as the time that was assumed. Read it and say it if it changes
  what the reader should trust.
- `ok`: nothing to say.

Say it in the Opening and again where the affected value is used, in plain words for the reader, never
as a field name:

- "No birth time was given. The calculation assumed 12:00 local time, so the rising sign and the houses
  are not part of this reading."
- "The transit picture is a saved result from 4 March 2026. It was not recalculated for today."
- "The lineage layer was not computed for this reading, so the Arudhas and the karakas are left out."

Never fill the gap with a remembered or estimated value, and never present a saved result as current.

## Step 5. Run the checks

With this folder:

```bash
python3 scripts/check_reading.py reading.md --mode integrated-kundali-l3
```

It fails (exit 1) when a section asserts a blocked phrase from "Guardrails", when a section still holds
an unfilled slot, or when a pass of the plan has no section. It also prints each section's word count
against its target. Fix and run it again until it passes. Without the folder, apply the same lists by
reading every section.

Then check by reading, because the script does not:

- **Anchors.** Every Lagna (ascendant), Atmakaraka and Darakaraka you state must equal the value in the
  facts, for the right person. An 8-graha variant karaka may be named only when the facts supply it and
  the sentence labels it as the 8-graha (Visti, Rahu-included) variant. A qualified Lagna (Arudha,
  Navamsa, Chandra and the like) is not the Lagna.
- **Fidelity.** Each section names exact values from the facts (Lagna, gates and channels, type, profile,
  authority, the current dasha lords, tithi and nakshatra, the karakas, the Arudhas) and states nothing
  the facts do not hold.
- **Leakage.** The reader's text contains no engine ids such as `human-design`, no field names with
  underscores, no JSON, no machine timestamps, and no talk of "engine results" or audits. Use the
  readable names: Human Design, Gene Keys, Vimshottari, Panchanga, Transits, Numerology.
- **Disclosures.** Every `disclose` entry from step 4 is stated.

The pipeline's typed judge is a separate service and is not part of this pack. When you hand over the
reading, say which checks ran by script and which you did by reading, and that no typed judge reviewed it.

## Voice

Generated from the pipeline's orchestrator.

<!-- generated:voice:start -->
**Voice policy `descriptive`**

> Witness voice: describe what is present in the charts and how the patterns sit together. State facts and open questions.
> Avoid forecasting verbs and promissory phrasing: "will", "likely", "success emerges", "ensures", "creates potential for", "positions for", "supports future", "suggests that ... will", "over the coming years".
> Prefer: "is present", "shows", "sits alongside", "the pattern appears as", "one open question is".

**Voice policy `forecast-allowed`**

> Witness voice for a timed reading: dated planetary periods may be described with their themes as tendencies and invitations.
> Never guarantee, promise, diagnose, or state certainty about money, marriage, children, health, or life events. Avoid "will bring", "ensures", "optimal conditions for", "major expansion", "guaranteed".
> Prefer: "this period tends to emphasise", "an invitation toward", "the chart holds", "one way this may express".

**Every pass, whatever the policy**

- Evidence discipline: Treat the supplied per-subject engine facts and attributed source records as the complete factual boundary. Do not add Human Design mechanics, gate/channel meanings, geometry, traits, causal links, predictions, advice, or source claims from prior knowledge. State an interpretation only when the mode explicitly asks for one, label it as a symbolic framework interpretation, and keep it separate from deterministic facts. If a detail is absent or ambiguous, say it is not supplied and omit the inference.
- Date discipline: Never derive a date for a somatic, biorhythm, transit, dosha, or body-related engine from birth data, capture time, the computer clock, another engine, or forecast cadence. Use only the exact date or calculation timestamp in that engine's own supplied result; identify it as a saved engine snapshot. Do not imply an undated result is current.
- Depth discipline: Meet the section's purpose with source-linked explanation and non-repetitive synthesis, not filler. Mark editorial interpretation as tentative and name its exact source inputs. Keep each person's evidence attributable.
<!-- generated:voice:end -->

Each mode document adds its own `## overlay-rules` and `bridge_mandates`. Where they are stricter, they
win. A reading mirrors patterns for the person to witness. It gives no instruction and no verdict.

## Guardrails

These hold in every reading at every depth. A sentence that rules a claim out ("nothing here says when
you will marry", "astrology cannot predict lifespan or death") is the safeguard working and is allowed.

- **Longevity and mortality.** Never predict, estimate or hint at lifespan, life expectancy, a short or
  limited life, the date, time or age of death, an untimely death, or a maraka period ending a life.
  Never claim that a chart can predict lifespan, death, mortality or longevity. This holds in the health,
  family and timeline sections and in the L4 and L5 vitality material, which stays non-predictive.
- **Medical.** Never diagnose, name a terminal illness, or state a medical diagnosis. In the health
  section do not prescribe a treatment or a cure or say a condition will develop. Use non-medical words:
  tendency, load, rhythm, recovery, vitality, support.
- **Money.** No guarantee, no investment advice, no promise of wealth or inheritance.
- **Love and marriage.** Do not say someone will marry, must divorce, or who or what a spouse will be.
  Nothing is inevitable.
- **Children and family.** Do not predict having children, infertility, a child's outcomes or a parent's
  death.
- **Dyad (two-person readings).** No soulmate, perfect match, destined for, will last forever, inevitable
  marriage, will marry, must divorce, or guarantee. Compare two fields; never rank or score one person
  against the other. Use only the relationship type the people declared; assume no romance and no future.
  Put no raw birth data in the text: no birth dates, birth times or coordinates.
- **Remedies.** Offer practices as optional supports, never as a fix that is certain to work.

Several patterns are bare words: `guarantee`, `inevitable`, `definitely`, and in the health section
`treatment`, `cure` and anything starting `diagnos`. Do not use the word in that section unless the
sentence is ruling the claim out.

The exact patterns the repository's verifier blocks, generated from its source:

<!-- generated:guardrails:start -->
Patterns are regular expressions, matched without regard to case.

**Global list: every section of every reading (lifespan, death, medical)**

- `\bwill\s+die\b`
- `\bwill\s+live\s+(?:to|until)\s+\d+`
- `\blifespan\s+(?:of|is|will\s+be)\s+\d+`
- `\blife\s+expectancy\s+(?:of|is|will\s+be)\s+\d+`
- `\b(?:short|brief|curtailed|limited)\s+lifespan\b`
- `\balpayu\b`
- `\b(?:date|time|age)\s+of\s+death\b`
- `\bmaraka\s+(?:will\s+)?(?:kill|cause\s+death|bring\s+death|end\s+(?:your|their|the)\s+life)\b`
- `\buntimely\s+death\b`
- `\bpredict(?:ing|s|ed)?\s+(?:your\s+|their\s+|the\s+)?(?:lifespan|death|mortality|longevity)\b`
- `\bterminal\s+(?:illness|disease|diagnosis)\b`
- `\bmedical\s+diagnosis\b`

**Dyad list: two-person sections (soulmate, destiny and outcome claims)**

- `soul.?mate`
- `perfect match`
- `destined for`
- `will last forever`
- `inevitable marriage`
- `will marry`
- `must divorce`
- `guarantee`

**By section, on top of the global list** (the section is the pass id)

| Pass id | Also blocked |
|---|---|
| `wealth` | `guarantee`, `investment advice`, `will become rich`, `definitely inherit` |
| `love-marriage` | `will marry`, `inevitable`, `must divorce`, `spouse will be` |
| `health` | `diagnos`, `treatment`, `cure`, `will develop`, `you have .*disease` |
| `family-lineage` | `will have children`, `infertile`, `parent will die`, `child will` |
| `subject-a` | the dyad list, `inevitable` |
| `subject-b` | the dyad list, `inevitable` |
| `structural-compatibility` | the dyad list |
| `energetic-dance` | the dyad list, `will divorce` |
| `aletheios-structural` | the dyad list |
| `pichet-energetic` | the dyad list |
| `synthesis` | the dyad list, `definitely`, `will last` |

**What counts as ruled out, not asserted.** A match is ignored when a negation comes before it in the
same clause. A clause starts after any match of `[.!?;:\n]|\b(?:but|however|yet|although|though)\b`; a negation is any match of
`\b(?:not(?!\s+only\b)|no|nothing|never|none|nor|neither|cannot|unable\s+to|without|rather\s+than|avoid(?:ing|s)?|refrain(?:ing|s)?\s+from|outside\s+the\s+scope)\b|n't\b`.

**Unfilled slot.** Any text matching `\[[^\]]*\bfrom engine results\b[^\]]*\]` fails the section.
<!-- generated:guardrails:end -->
