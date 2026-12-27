# @noesis/witness-pipeline

Premium integrated reading pipeline for Selemene consciousness engines. Ported from `witness-agents/` with dependency injection for testability.

## Overview

This package provides:

1. **Selemene Fetcher** — Typed client for Selemene engine API with parallel fetch
2. **Engine Routing** — Maps engines to Aletheios/Pichet/Dyad synthesis pillars
3. **Mode Parser** — Parses reading-mode Markdown documents into typed config
4. **Integrated Orchestrator** — Multi-pass reading orchestrator driven by mode documents
5. **Source Pack Factory** — Creates deterministic source packs (manifest, reading, questions)
6. **Chain Audit** — Validates engine results against deterministic-fact gates

## Installation

```bash
# From workspace root
npm install

# Or add to another package
npm install @noesis/witness-pipeline
```

## Quick Start

```typescript
import {
  fetchAllEngines,
  loadSelemeneKey,
  ENGINE_ROUTING,
  runChainAudit,
  createSourcePack,
} from '@noesis/witness-pipeline';

// 1. Fetch engine results
const apiKey = await loadSelemeneKey();
const birthData = {
  date: '1990-01-15',
  time: '14:30',
  timezone: 'America/New_York',
  latitude: 40.7128,
  longitude: -74.006,
};

const results = await fetchAllEngines(birthData, {
  api_key: apiKey!,
  engines: ['vimshottari', 'human-design', 'gene-keys', 'panchanga'],
});

// 2. Audit for deterministic gate
const audit = runChainAudit({
  personId: 'user-123',
  readingMarkdown: '...generated reading...',
  engineResults: results,
});

if (!audit.passed) {
  console.error('Audit blockers:', audit.blockers);
}

// 3. Create source pack
const pack = await createSourcePack({
  personId: 'user-123',
  readingMarkdown: '...generated reading...',
  engineResults: results,
  outputDir: './output/readings/user-123',
});

console.log('Manifest:', pack.manifest);
console.log('Paths:', pack.paths);
```

## Engine Routing

Each Selemene engine is routed to a synthesis pillar:

| Engine | Routing |
|--------|---------|
| vimshottari | aletheios-primary |
| human-design | aletheios-primary |
| enneagram | aletheios-primary |
| i-ching | aletheios-primary |
| numerology | aletheios-primary |
| biorhythm | pichet-primary |
| vedic-clock | pichet-primary |
| biofield | pichet-primary |
| face-reading | pichet-primary |
| nadabrahman | pichet-primary |
| panchanga | dyad-synthesis |
| gene-keys | dyad-synthesis |
| tarot | dyad-synthesis |
| sacred-geometry | dyad-synthesis |
| sigil-forge | dyad-synthesis |
| transits | dyad-synthesis |

**Aletheios-primary**: Structural patterns, temporal cycles, archetypal maps  
**Pichet-primary**: Somatic/vitality layer, bioelectric field, circadian rhythms  
**Dyad-synthesis**: Cross-domain engines requiring both pillars to weave

## Deterministic Gate

The audit system enforces a minimum of 3 deterministic engines for any reading:

**Deterministic engines** (reproducible from birth data alone):
- panchanga, vimshottari, human-design, gene-keys, numerology
- biorhythm, vedic-clock, transits, enneagram

**Oracle engines** (require moment-of-asking randomness):
- tarot, i-ching, sacred-geometry, sigil-forge

**Somatic engines** (require real-time body data):
- biofield, face-reading, nadabrahman

When `deterministicOnly: true`, oracle and somatic engines are blocked.

## Mode Documents (L0–L5 & Partner Synastry)

The integrated kundali spine uses 12 canonical passes (`opening`, `convergence-map`, `vedic-foundation`, `karmic-architecture`, `career-dharma`, `wealth`, `love-marriage`, `health`, `family-lineage`, `master-timeline`, `remedies-practices`, `final-synthesis`) with level-tuned word targets, register variants, Parashara → Jaimini diagnostic ordering, and deterministic anchor precedence:

| Mode Doc | Level | Word Target | Vedic Layer Gate |
|----------|-------|-------------|------------------|
| `modes/integrated-kundali-l0.md` | L0 | 15k–21k | Baseline 12-pass integrated kundali |
| `modes/integrated-kundali-l1.md` | L1 | 8k–12k | Plain-language Lagna, Moon nakshatra, MD/AD/PD, basic 7-graha AK/DK |
| `modes/integrated-kundali-l2.md` | L2 | 10k–14k | Pattern-not-pathology shadow framing (no Siddhi), basic 7-graha AK/DK |
| `modes/integrated-kundali-l3.md` | L3 | 12k–16k | Parashara → Jaimini Arudhas (`AL/A7/UL/A4`), D10 Jupiter niche, 5th-lord axis, Gandanta, Personal Akshaya Tritiya, shallow-DK & female-chart caveats |
| `modes/integrated-kundali-l4.md` | L4 | 14k–18k | Full 8-layer Dig/Kala Chakra, labelled 7- vs 8-graha Visti comparison, contemplative Siddhi horizon, bounded non-predictive vitality |
| `modes/integrated-kundali-l5.md` | L5 | 20k–28k | Full L4 depth + explicit epistemic limits (what is known / unknown / invited) |
| `modes/partner-synastry.md` | L2 | 3.2k–5k | Dual-subject 4-pass dyad synastry (Aletheios/Pichet/Synthesis), Kala Chakra AK↔DK asymmetry, cross-chart Arudha locks, zero raw birth data |

## Dyad Synastry Runner (`scripts/dyad-synastry-runner.ts`)

Run a two-subject comparative reading driven by `modes/partner-synastry.md`:

```bash
pnpm --filter @noesis/witness-pipeline exec tsx scripts/dyad-synastry-runner.ts <pair-input.json> <output-dir> [--live]
```

Or invoke `runDyadSynastry()` programmatically with two subjects' engine results and an optional `noesis.vedic-lineage.v1` bundle. Every pass formats all subjects into `{{engine_results}}` and `{{engine_facts}}`, validates per-subject deterministic anchors, and writes a verified source pack with zero raw birth data.

Without `--live` the prose comes from a stub LLM, not a model. The run is then labelled `llm_mode: "stub"` in `dyad-result.json` and in the source-pack `manifest.json`, and final verification fails with the blocker `llm:stub` (exit code 1). `scripts/solo-l0-runner.ts` labels `new-l0-result.json` and its manifest the same way. Only a `--live` run can verify. `scripts/batch-research-loop.ts` runs the solo runner without `--live` unless it is given `--live` itself, and counts those runs as `stub`: not passed, not failed, and not an error.

## Vedic Lineage Fetcher (`fetchVedicLineage`)

Fetch canonical `noesis.vedic-lineage.v1` profiles or dyad bundles from `POST /api/v1/charts/vedic-lineage` using derived sidereal longitudes only (zero raw birth data):

```typescript
import { fetchVedicLineage } from '@noesis/witness-pipeline';

const lineage = await fetchVedicLineage(
  [
    { id: 'partner-a', chart: { lagna: 222.1, positions: { Sun: 135, Moon: 119.5, Mars: 3.6, Mercury: 124.5, Jupiter: 95, Venus: 32, Saturn: 298.2, Rahu: 269, Ketu: 89 } } },
    { id: 'partner-b', chart: { lagna: 38.5, positions: { Sun: 40, Moon: 20, Mars: 15, Mercury: 55, Jupiter: 100, Venus: 70, Saturn: 310, Rahu: 200, Ketu: 20 } } },
  ],
  { api_key: apiKey! },
);
```

## Deterministic Anchor Precedence & Global Safety Guardrails

- **Anchor precedence (`anchor_contradiction_gate`):** `auditSectionOutput()` validates prose Lagna, 7-graha default AK/DK, and labelled 8-graha Visti variant AK/DK against deterministic engine anchors with per-subject attribution (catching partner-swapped claims while ignoring qualified Lagnas such as Arudha/Upapada/Navamsa/D9/Chandra Lagna). Contradictions fail `runFinalVerification()`.
- **Global longevity, mortality, medical & dyad guardrails (`guardrail_gate`):** Positive predictions about lifespan, death dates, maraka fatalities, medical diagnoses, or deterministic soulmate/destiny claims fail in any section and block `runFinalVerification()`, while clause-negated disclaimers (e.g. *"astrology cannot predict lifespan or death"*) pass.
- **Complete-section Jev judging:** When `fullContext` is false and a section exceeds `maxChars` (default 12,000), `createJevPassGate()` splits the section into overlapping chunks covering 100% of the text and aggregates verdicts fail-closed.

## Scripts

```bash
# Run unit tests
npm run test

# Run smoke test
npm run smoke

# Type check
npm run typecheck

# Build
npm run build
```

The smoke test also renders a synthetic L0 source pack to HTML/PDF with the
test brand fixture and fails if final verification reports any blocker.

## Rendering L0 artifacts to HTML/PDF

After generating a source pack, render the `local/` artifacts:

```bash
PREMIUM_ASSETS_ROOT=/path/to/723/witness-agents-archive \
BRAND_CONFIG_PATH=/path/to/brand-docs-final/tryambakam-noesis-aleph/brand-config.yaml \
  pnpm --filter @noesis/witness-pipeline exec tsx scripts/l0-render.ts <person-id>
```

This reads `.premium-assets-witness-<person-id>/<person-id>/source-pack/` under
`PREMIUM_ASSETS_ROOT` and writes:
- `local/reading.html`
- `local/reading.pdf`

Brand tokens come from `BRAND_CONFIG_PATH` (or an explicit `brandConfigPath`
passed to `renderLocalArtifacts`). PDF rendering uses Playwright 1.63.0; install
its browser once with `npx playwright install chromium`.

To move an older `new-l0-flow/` output into this layout, run
`runbooks/migrate-harshita-l0.sh <src-new-l0-flow-dir> <dst-person-dir>` from
the repo root.

## API Reference

### Selemene Fetcher

```typescript
// Fetch all engines in parallel
fetchAllEngines(birthData: BirthData, opts: FetchOptions): Promise<SelemeneEngineOutput[]>

// Fetch canonical noesis.vedic-lineage.v1 profile or dyad bundle (derived longitudes only)
fetchVedicLineage(subjects: VedicLineageSubjectInput[], opts: FetchVedicLineageOptions): Promise<SelemeneEngineOutput>

// Load API key from env or ~/.claude/.env
loadSelemeneKey(): Promise<string | undefined>

// Constants
SELEMENE_BASE_URL: string
SELEMENE_ENGINE_IDS: readonly string[]
ENGINE_ID_MAP: Record<SelemeneEngineId, WitnessEngineAlias>
ENGINE_ROUTING: Record<SelemeneEngineId, RoutingMode>
```

### Mode Parser

```typescript
// Parse a mode document from string
parseModeDocument(content: string): ParsedModeDoc

// Parse from file path
parseModeDoc(filePath: string): ParsedModeDoc

// Get pass template for a specific pass and register
getPassTemplate(doc: ParsedModeDoc, passId: string, register: RegisterBand): string

// Get target word count for a register
getTargetWordsForRegister(doc: ParsedModeDoc, register: RegisterBand): { min: number; max: number }

// Summarize lessons from mode doc
summarizeLessons(doc: ParsedModeDoc): string
```

### Orchestrator

```typescript
class IntegratedReadingOrchestrator {
  constructor(opts: OrchestratorOptions)
  run(input: OrchestratorInput): Promise<OrchestratorOutput>
}

interface OrchestratorOptions {
  mode: ParsedModeDoc;
  llm: (system: string, user: string, options: { max_tokens: number }) => Promise<string>;
}
```

### Source Pack Factory

```typescript
createSourcePack(input: SourcePackInput): Promise<SourcePack>

interface SourcePackInput {
  personId: string;
  readingMarkdown: string;
  engineResults: SelemeneEngineOutput[];
  outputDir: string;
  deterministicOnly?: boolean;
}
```

### Chain Audit

```typescript
runChainAudit(input: AuditInput): AuditResult

interface AuditResult {
  person_id: string;
  blockers: string[];
  warnings: string[];
  facts_count: number;
  passed: boolean;
}
```

## License

MIT
