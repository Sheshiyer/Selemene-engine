# Six responses now say when they are not real computation — 2026-12-27

- **Vimshottari:** `birth_data.timezone` and `options.timezone` accept any IANA zone (with daylight saving) or a `±HH` / `±HH:MM` offset. Before, every named zone except `Asia/Kolkata`, `Asia/Calcutta`, `UTC` and `GMT` was read as UTC, so timelines for births elsewhere were computed from the wrong instant; **those timelines change.** A zone that cannot be resolved is a 422 `VALIDATION_ERROR`. `moon_longitude` mode requires `options.birth_date` (it defaulted to `2000-01-01`) and returns the same 422 without it.
- **Biofield:** the birth-data (Vedic) path takes signs from Lahiri sidereal longitude, as transits and panchanga do. It used tropical longitude, so most planets sat one sign late; **dignities, chakra metrics and interpretation text change.** The response shape does not.
- **Financial Biosensor:** `metadata.fallback_used` is set when a source engine fell back or could not be read (it was always `false`). New `result.provenance.sources[]` (`engine_id`, `available`, `backend`, `fallback_used`) and `result.provenance.fallback_used` say which.
- **Face Reading:** `analysis.is_mock_data` stays `true` on the simulated path when a `consent` or `quality` option is present (it was forced to `false`).
- **Witness dyad:** when the synthesis call fails, `POST /api/v1/witness/interpret` returns the rule-based dyad in full with `llm_powered: false`. It used to return two model-written pillars, an empty `synthesis` and `witness_question`, and `llm_powered: true`. Model text and rule-based text are never mixed in one response. The six-field response shape is unchanged. The execution log records the status code of the failure, not the provider's response body. The daily job still does not store such a day and retries it.
- **Witness pipeline runners:** `solo-l0-runner` and `dyad-synastry-runner` write `llm_mode: "live" | "stub"` into the result file and the source-pack manifest, and final verification fails with `llm:stub` on a stub run. **Without `--live` both runners now exit 1.** `batch-research-loop` counts such runs as `stub` (not passed, not failed, not an error) and takes `--live` to pass on.
- Nothing is deployed, and saved readings are not rewritten.

# Seed validation for TypeScript engines — 2026-11-10

- A non-integer or non-finite `seed` (such as `1.5`) no longer crashes tarot, enneagram, sacred-geometry or sigil-forge with a `RangeError` (a sidecar 500 `CALCULATION_ERROR`). They now reject it as a 422 `INVALID_SEED` validation error with `details.field: "seed"`, the code I Ching already used. Integer and omitted seeds behave as before; I Ching keeps its stricter nonnegative-safe-integer rule.

# Seeded randomness for small seeds — 2026-11-09

- `SeededRandom` (shared by every TypeScript engine) now mixes the seed with SplitMix64, so small seeds such as 0, 42 or 1401 no longer start from nearly identical states. Before, the first draw was below 0.5 for every seed from 0 to 99,999, which skewed tarot shuffles, I Ching casts, sacred-geometry selection and witness templates.
- Keep the xorshift128+ state to 64-bit words (the shift was never masked, so the state grew without bound) and derive `next()` from the top 53 bits so it can never return 1.
- I Ching no longer discards 16 draws to work around the bias, and its seed-bias test uses a chi-square bound instead of a fixed per-cell tolerance that an ideal generator fails about one block in five.
- **Seeded output changes for every TypeScript engine:** the same seed now gives a different reading than before. Committed seeded fixtures are regenerated from the engines; saved readings are not rewritten.

# Witness prompts across the bridge and API — 2026-11-07

- Carry every TypeScript engine's `witness_prompts` (prompt, context, themes) through the bridge, the API envelope, the Rust SDK and the TUI instead of collapsing them to the first prompt's text. `witness_prompt` is still the first prompt, and engines that supply no list keep the single-prompt envelope.
- Sacred geometry labels each witness prompt beneath the deterministic result: its template family, inquiry versus guidance, and the `result.*` fields it was filled from. The meditation text and its fixed duration suggestion are marked as guidance; prompt wording is unchanged.
- Fix the TypeScript SDK's `EngineOutput.witness_prompts` type (the API sends objects, not strings) and the premium-asset pipeline's fallback, which took the whole prompt object instead of its text.
- Saved readings still store only the first prompt; this change does not publish packages or deploy services.

# I Ching provenance across SDK, TUI, workflows and readings — 2026-11-07

- Rust SDK `workflow()` now keeps each engine's contract provenance from `engine_results` (it previously read only `engine_outputs`, which never carries it). Missing or malformed blocks are skipped, never invented.
- Pin real seed-42 I Ching sidecar, `/calculate` and workflow fixtures, and probe the bridge, API, persisted reading shape, Rust SDK, Markdown/text/JSON reports, TUI screens and TS SDK. Saved readings keep `result.derivation`; the contract block stays response-only, as before. Nothing is deployed.

# Rust SDK/TUI contract provenance — 2026-11-04

- Preserve valid API contract provenance through the shared Rust output type, SDK client, TUI result screen and JSON/Markdown/text reports, without adding required fields to public output constructors.
- Keep contract provenance separate from engine-owned attribution; reject malformed/conflicting new envelope blocks and preserve legacy outputs without inventing provenance.
- Refresh the synthetic sacred-geometry round-trip fixtures against the construction code already on main; distinguish calculated geometry from unimplemented rendering.
- Add focused core, bridge, API, SDK, TUI and TypeScript probes. Existing saved readings and the separate Daily repository are unchanged; this change does not publish packages or deploy services.

# I Ching bridge provenance regression — 2026-11-04

- Keep contract provenance, cast derivation and separate hexagram text attribution unchanged through the Rust bridge.

# Enneagram bridge provenance regression — 2026-11-04

- Keep assessment versus user-supplied provenance, confidence and answer coverage unchanged through the Rust bridge.

# Biofield provenance documentation — 2026-11-04

- Remove the stale statement that Biofield does not report Moshier fallback; the existing table and implementation already describe that behavior correctly.

# Panchanga API method and provenance fields — 2026-11-04

- Carry `position_source`, `birth_time_assumed`, `vara_basis` and `ayanamsa_degrees` through OpenAPI and the legacy Panchanga response.
- Test explicit/missing-time behavior and the ayanamsa against the native calculation. These fields are additive; saved readings and Daily files are unchanged.

# Panchanga 3.3.2 calculation corrections — 2026-11-04

- Keep daily `current_time` as its UTC instant and resolve IANA timezones with dated DST rules; reject unknown zones rather than silently treating them as UTC.
- Take vara from the local civil date and report `vara_basis: local_date`; calculate and report the dated Swiss Ephemeris Lahiri ayanamsa instead of subtracting a fixed 23.72 degrees.
- Separate cache identity by mode, instant, timezone and missing-versus-explicit birth time, preventing reuse of the old cache entries.
- Report the engine calculation version as 3.3.2 and keep the Vedic adapter's ayanamsa consistent with the value actually applied.
- Document result changes and DST ambiguity behavior in the [Panchanga reference](docs/engines/panchanga.md). Synthetic regression fixtures are updated; existing saved readings and the separate Daily repository are unchanged. This source change does not deploy or recalculate stored results.

# Render source preservation and repository ownership — 2026-11-04

- Preserve 54 original generated PNGs and their two prompt manifests, with the dark set identified as the selected brand direction.
- Document exact dimensions, historical generation limits and the optional offline lens helper.
- Clarify that Noesis Daily owns its application and personal readings in a separate private repository.
- Keep the original historical handoff and unrelated unfinished source in private recovery; this change does not deploy a service.

# Enterprise image and audio generation — 2026-11-03

- Added an explicit Cloudflare Workers AI Sigil provider for the existing account, with inference-only credentials, honest MIME/provider metadata and no fabricated image-seed claim.
- Fixed bridge constructors ignoring the configured timeout and bounded NVIDIA image requests.
- Verified real Raaga WAV generation, R2 upload/reuse and downloaded audio integrity; retained consent requirements and the original Enterprise key.

# Enterprise key tooling repair — 2026-11-03

- Added a replay-safe compatibility migration for legacy Biofield baselines missing the notes column, preserving their existing data and dependencies.
- Applied pending desktop-session and reading-job migrations to staging and production; verified baseline creation/comparison/export and job-store availability.
- Replaced retired Enterprise NVIDIA role endpoints with a live-verified supported endpoint and disabled its reasoning mode to retain the response budget for complete Witness output.
- Verified the original Enterprise key across 19 engines and six workflows; recorded provider/fallback limits in the [audit evidence](docs/release/enterprise-key-full-audit-2026-11-03.md).

# Admin API key creation and tiers — 2026-11-03

- Fixed API key creation by supplying the missing lifecycle INSERT value and retaining atomic audit events.
- Simplified the admin form to Basic, Pro, and Enterprise with server-owned engine scopes, access levels, and rate limits.
- Preserved restricted-key intent and engine scopes across tier changes, role changes, and rotation; serialized rotation with tier changes to prevent stale privilege restoration.
- Added protected nonsecret tier metadata, inline creation errors, and duplicate-submit protection.
- Preserved the recent minimal-input Numerology/Biorhythm behavior and embedded-mode build inclusion.
- Verified on staging and the production admin dashboard at `144.tryambakam.space`; see [release evidence](docs/release/admin-api-key-tiers-2026-11-03.md).

# 3.3.1 — Dodo-free billing production release (2026-09-08)

> [Production release record](https://github.com/Sheshiyer/Selemene-engine/releases/tag/release-3.3.1-free-mode-20260908)
> deployed from main commit `561c3e47` through workflow
> [34258440332](https://github.com/Sheshiyer/Selemene-engine/actions/runs/34258440332).

## Billing / Dodo Payments

- Preserved billing route and SDK endpoint shapes while making Dodo access an
  explicit release mode.
- Defaulted missing `BILLING_MODE` to `free`; added a hard `disabled` mode.
- Kept admin control limited to `free` and `disabled`; admin cannot enable
  paid Dodo behavior.
- Documented that historical Dodo subscription and promotion rows are audit
  records, not verified current entitlements.

## Tarot truth

- Added a deterministic three-card Tarot fixture and replay assertion.
- Preserved the explicit non-claim: this implementation does not expose
  generated, fallback, or unavailable Tarot paths.

## Distribution and operations

- Added Rust TUI package metadata and a source-first package README.
- Updated public SDK, bridge, and engine-SDK package metadata and docs.
- Added external release gates for CI, registry receipts, Railway, Cloudflare,
  Vercel, image provenance, rollback, and payment evidence.
- Production is promoted in free mode with API/admin smoke passing. Rust SDK,
  TUI, and other registry publication remain held pending dependency-chain
  receipts; Dodo payment promotion is disabled.

# Release v0.1.1 — witness-pipeline (Patch)

> **Tryambakam Noesis · Selemene Engine**
> Patch release for the report quality and learning infrastructure.

**Commit:** `7eb2773f`  
**Tag:** `v0.1.1-witness-pipeline`

---

## What's New

### Universal Per-Section Rubric Matrix
- Added `SectionRubric` + `auditSectionOutput()` with deterministic checks:
  - Word-count fit (80-125% pass)
  - Deterministic fact grounding (Vedic/HD/Gene Keys/panchanga terms)
  - Integrated layering (distinct systems counted)
  - Guardrail gates for wealth, love-marriage, health, family-lineage
  - Model requested/used + latency per pass
- Kundali-L0 specific thresholds (e.g. master-timeline: 8 facts / 3 layers min)
- Rubrics persisted to source-pack `manifest.quality.sections`

### Post-Report Pattern Extraction + Vectorize Safety
- `ExtractedPattern` type + `extractReportPatterns()`
- Filters: only sections passing guardrail + layering gates
- Anonymization of subject names
- `NoopPatternVectorStore` (default)
- `renderRetrievedPatternsForPrompt()` labels patterns as **non-deterministic context** (never facts)
- Patterns attached to `OrchestratorOutput.patterns[]`

### Report Intake Schema (Required Before Generation)
- `ReportGenerationRequest`, `ReportSubjectInput`
- `NormalizedLocation` (display_name, lat, lng, IANA timezone, provider, confidence)
- `isCompleteReportRequest()` — blocks generation until every subject has confirmed normalized location
- Manual coordinate fallback + question builder for gender + birthplace confirmation
- Gender vs `sex_for_external_chart_source` separation

### Report Levels (L0-L5) Separate from Consciousness Register
- `report_level` metadata in mode frontmatter
- Parser support + validation
- Annotated: `integrated-kundali-l0` (L0), `birth-blueprint` (L1), `integrated-reading` (L3)

### Source Pack Learning Provenance
- `pattern_learning: { extracted, upserted, skipped }` in `manifest.quality`
- Server-side `build_section_rubrics` for Rust API parity (kundali-l0 contract test asserts 12 sections)

### Version Bump
- `@noesis/witness-pipeline`: `0.1.0` → `0.1.1`

---

## Verification
- witness-pipeline: 36/36 green
- @noesis/sdk: 9/9 green
- noesis-api contract tests: 4/4 (including `assets_generate_supports_integrated_kundali_l0_mode` asserting sections rubric matrix)
- Typechecks: clean (witness-pipeline + sdk)

---

## Notes for Future Releases
- This is a **patch** addition. No breaking changes to existing `/witness/interpret` or public SDK surfaces.
- Retrieved patterns are **synthesis aids only** — current chart data always overrides.
- Next: real Vectorize binding + retrieval in Cloudflare worker (see `docs/plans/2026-07-04-cloudflare-vectorize-pattern-memory.md`).

---

**Full plan:** `docs/plans/2026-07-04-universal-report-rubric-vector-hardening.md`

# Release v3.3.0 — Billing Operator Surface

> **Tryambakam Noesis · Selemene Engine**
> Production release shipping the complete Dodo Payments admin billing dashboard, schema migrations, and billing-admin role.

---

## What's New

### Admin Billing Dashboard (`apps/admin-web`)

The operator billing surface is now live at `/billing` inside the dedicated admin app (`admin-web`, port 3001 / `144.tryambakam.space`).

| Route | Surface |
|---|---|
| `/billing` | Overview: subscription counts, free users, MRR estimate |
| `/billing/subscriptions` | Paginated Dodo subscription table, status filter |
| `/billing/subscriptions/[id]` | Single subscription detail + force-cancel |
| `/billing/webhook-events` | Last 100 processed webhook events |
| `/billing/reconcile` | Latest drift report + trigger command |
| `/billing/plans` | Plan catalog (read-only) |

Previously this surface existed in `biofield-web` (the user-facing app). It has been moved to the dedicated `admin-web` operator surface where it belongs — `biofield-web` retains no admin routes.

### Backend Admin Billing Endpoints (Rust, `noesis-api`)

All billing endpoints shipped in #683 and are now correctly wired to `admin-web`:

```
GET  /api/v1/admin/billing/overview
GET  /api/v1/admin/billing/subscriptions
GET  /api/v1/admin/billing/subscriptions/:id
POST /api/v1/admin/billing/subscriptions/:id/cancel
GET  /api/v1/admin/billing/webhook-events
GET  /api/v1/admin/billing/reconcile/drift
POST /api/v1/admin/billing/reconcile/run
GET  /api/v1/admin/billing/plans
```

All endpoints are gated behind `admin:billing:read` (or `:cancel` / `:reconcile:trigger` for mutating operations).

### New Role: `billing-admin`

A new role scoped exclusively to the billing surface. Deliberately disjoint from `admin` so billing access does not grant user-admin privileges (and vice versa). `platform-admin` retains full access via `admin:*` wildcard.

Permissions granted by `billing-admin`:
- `admin:billing:read`
- `admin:billing:subscriptions:cancel`
- `admin:billing:reconcile:trigger`

Grant via SQL — see `runbooks/admin-billing-dashboard.md`.

### Schema Migrations Applied to Production

| Migration | Description |
|---|---|
| `010_user_roles_account_state` | `user_roles` + `user_account_state` tables |
| `011_api_key_events` | API key event log |
| `012_usage_partition_maintenance` | Usage log partition maintenance |
| `013_history_sync_schema` | History sync schema |
| `014_plan_catalog_billing_subscriptions` | Plan catalog + `billing_subscriptions` + `user_active_plan_resolutions` view + legacy backfill |
| `020_dodo_payments_columns` | `dodo_customer_id` on users, `dodo_product_id` on plan_catalog, `metadata` on subscriptions |
| `021_processed_webhook_events` | Processed webhook event deduplication table |
| `022_engine_usage_monthly` | Monthly engine usage aggregation |
| `023_reconcile_runs` | Reconcile run persistence — admin dashboard drift surface |

### Runbook

Full operator guide, grant SQL, common tasks, and failure modes:
`runbooks/admin-billing-dashboard.md`

---

## Breaking Changes

None. All schema changes are additive. The billing surface move from `biofield-web` to `admin-web` is internal — no user-facing routes changed.

---

## Packages

| Package | Version | Description |
|---|---|---|
| `noesis-api` | 3.3.0 | Axum HTTP server — admin billing endpoints, billing-admin role resolution |
| `noesis-auth` | 3.3.0 | JWT + API key auth — billing-admin role + permissions expansion |
| `noesis-data` | 3.3.0 | Admin repository — billing overview, subscription CRUD, webhook events, reconcile |
| `noesis-core` | 3.3.0 | Shared traits (no changes) |
| `noesis-orchestrator` | 3.3.0 | Multi-engine orchestration (no changes) |
| `noesis-witness` | 3.3.0 | Witness prompt generation (no changes) |
| `apps/admin-web` | 3.3.0 | Next.js operator dashboard — `/billing` surface, billing nav routes |

---

## Upgrade Notes

If running a self-hosted instance, apply all migrations `010` through `023` in sequence before deploying this release. The `reconcile_runs` table (`023`) is required for the `/billing/reconcile` page to render; without it the page shows "No reconcile run recorded yet" which is correct but requires the table to exist.

Full migration files are in `supabase/migrations/` and `migrations/`.

# Changelog

All notable changes to the Tryambakam Noesis Engine project.

## [3.3.0] - 2026-05-08

### Added
- Admin billing dashboard at `/billing` in `apps/admin-web` — overview, subscriptions, webhook events, reconcile, plans
- New `billing-admin` role scoped to billing surface only (`admin:billing:read`, `:subscriptions:cancel`, `:reconcile:trigger`)
- Backend Rust admin billing endpoints: `/api/v1/admin/billing/*` (overview, subscriptions CRUD, webhook events, reconcile drift/run, plans)
- Schema migrations 010–023 applied to production: `user_roles`, `billing_subscriptions`, `plan_catalog`, `processed_webhook_events`, `engine_usage_monthly`, `reconcile_runs`
- `supabase/migrations/20260508000023_023_reconcile_runs.sql` — reconcile cron run tracking
- Operator runbook: `runbooks/admin-billing-dashboard.md` with grant SQL, common tasks, failure modes

### Changed
- Admin billing surface moved from `biofield-web` (user app) to `admin-web` (operator app) — no user-facing routes changed
- `apps/admin-web` now points to `https://selemene.tryambakam.space` for API calls

### Fixed
- `/api/v1/admin/billing/overview` was returning 500 due to missing `billing_subscriptions` schema — resolved by applying migrations
- `/api/v1/admin/usage/summary` was returning 500 due to missing `engine_usage_monthly` table — resolved
- `/api/openapi.json` was returning 404 in production — fixed by enabling `ENABLE_SWAGGER_UI=true` in Railway environment

### Docs (P1-W1/W2)
- `docs/DRIFT_REPORT_v3.3.md` — master audit: 84 routes, 52% doc coverage gap, SDK status, llms.txt gaps
- `llms.txt` updated: product name "Selemene Engine" → "Noesis", added version 3.3.0, billing/admin/readings/witness sections, reading-object contract, consumer URLs
- `docs/api/README.md` updated: admin billing, admin analytics, user billing, biofield, witness, auth OAuth sections added
- `docs/api/billing.md` created: full user-facing billing endpoint reference (balance, subscription, checkout, portal, credit model)
- `docs/api/admin-analytics.md` created: operator analytics (billing overview, subscriptions, usage summary, analytics, top consumers, plans) with type-gotcha doc for `range_days`
- `docs/api/admin-reconcile.md` created: drift detection, reconcile run, reconcile history, migration 023 how-to
- `docs/API_QUICKSTART.md`: version string fixed (3.0.0 → 3.3.0), reading-object contract section added, billing/readings curl examples added

## [3.2.0] - 2026-05-05

### Added

**WitnessOS Biofield Viewer — Geometry-First UI (`feat/viewer-metrics-ui`)**

*Biofield cosmogram v4*
- Borderless floating geometry panels — 6 metrics (ENERGY / SYMMETRY / COHERENCE / COMPLEXITY / REGULATION / COLOR FIELD) with correct PIP spec names (Light Quanta, Bilateral, Hurst·Pattern, Fractal Dim, OFA·Lyapunov, GLCM·Spectral)
- SVG 800×800 viewBox, arc progress rings + geometric icons per metric, click-to-collapse panels
- Responsive layout: `flex: 1 1 0` container (min 42dvh, max 72dvh)

*Viewer page — WitnessOS void-field redesign*
- Full `#070B1D` void canvas — no gradients, no card backgrounds, no borders
- Right panel divider replaced with thin gold gradient geometry rule (absolute positioned SVG-style div)
- Witness Dyad: all card borders/backgrounds removed → floating text with diamond SVG glyphs as agent markers
- Agent text floats with left-padding indent; synthesis separated by thin emerald geometry line
- Capture result: no card — inline separator + mono metric baseline rows
- Session strip: thin gold geometry gradient line replaces solid border-top; account/session/tier as single baseline row

*PIP viewer panel — circular portal*
- Camera feed clipped to circle via `borderRadius: 50%` + `overflow: hidden`
- Radial vignette blends circle edges into void field
- `PortalRings` SVG overlay: concentric dot rings, 12 radial spokes, 4 metric arc sectors in ring halo band
  - COH / SYM / LUM / REG arcs sweep proportional to live metric values, colored per consciousness spectrum
- Status pills replaced with 3 floating geometry dots (top-center of portal ring)
- Action bar replaced with geometry node buttons: diamond glyph + spaced-caps labels (OPEN FIELD / CAPTURE / PAUSE / CLOSE)
- Idle state: animated flower-of-life + concentric dot rings geometry placeholder
- Calibrating state: spinning gold arc ring + pulsing emerald dot overlay
- MetricRow progress bars replaced with `LiveMetricArcs` SVG arcs embedded in portal ring

*NVIDIA NIM tier-aware LLM witness*
- `crates/noesis-witness/src/llm.rs` — tier-aware client using NVIDIA NIM / OpenRouter
- Model mapping: free → kimi-k2/minimax, standard → gpt-oss-120b, enterprise → nemotron-49b
- Fallback chain: NVIDIA NIM → OpenRouter → rule-based witness
- `POST /api/v1/witness/interpret` multi-engine LLM endpoint: takes birth data + live biofield scores, invokes all available engines, synthesizes Aletheios/Pichet dyad via LLM

### Fixed

- GLSL shader `scale` constant undeclared — was referenced as `scale` in fragment shader but only documented in a comment; added `const float scale = 1.0 / PERIOD;` (≈ 16.7) to constants block, fixing `ERROR: 0:163: 'scale' : undeclared identifier` that prevented WebGL render loop from starting

### Changed

- `PIPViewerPanel` no longer uses `biofield-panel` / `biofield-form-panel` CSS classes — pure void-field container
- Viewer page right panel background: pure `#070B1D` (was blue gradient `#070B1D → #0a0e20 → #0E1428`)
- All inline `border` properties in viewer removed — geometry SVG lines define visual separation

---

## [3.1.0] - 2026-04-30

### Added

**API Input Validation Hardening (#462)**
- `validate_engine_input()` helper called at the API boundary in both `calculate_handler` and `execute_workflow_by_id` before any engine compute
- Validates `birth_data` coordinate bounds (latitude ∈ [-90, 90], longitude ∈ [-180, 180]) → 422 on violation
- Caps `options` map at 64 keys to prevent unbounded memory usage → 422 on violation
- Uses the standard `ErrorMapper::response` path so errors carry `trace_id`

**Security Audits (#459, #460)**
- `cargo audit` clean: 0 vulnerabilities; 6 unmaintained-crate warnings are pre-existing and noted
- JWT implementation confirmed OWASP-compliant: HS256 enforced, required claims `exp`/`iat`/`sub` validated, 24-hour expiry, no algorithm=none path

**API Migration Guide (#472)**
- New doc: `docs/api/migration-v2-to-v3.md` — covers base URL, auth changes, `EngineInput` schema, engine/workflow renames, response envelope changes, error format, and new endpoints

### Changed
- All crate versions bumped from `3.0.0` → `3.1.0` (#474)
- `health` endpoint now reports `version: "3.1.0"`

---

## [2.2.0] - 2026-04-30

### Added

**Biorhythm — Secondary Cycles & Compatibility**
- `spiritual` (53-day) and `aesthetic` (43-day) cycles now fully integrated as `CycleResult` fields in all engine outputs (#371, #372)
- `spiritual` cycle included in critical-day detection across 6 cycles (#372)
- 7-day `forecast` array includes `aesthetic` and `spiritual` percentage values for every day
- `partner_birth_date` option: pass a partner's birth date in `EngineInput.options` to receive a `compatibility` block with per-cycle scores (physical, emotional, intellectual, intuitive) and an equal-weighted `overall` score (#394)

**Daily Practice Workflow**
- `transits` engine added as the 4th participant in the `daily-practice` workflow (#416)
- `DailyPracticeSynthesizer` now references aesthetic and spiritual cycle levels in the synthesis summary when they are at notable values (> 80% or < 20%) (#393)
- Secondary rhythm signal included in synthesis summary text

**Full Spectrum Workflow**
- `partner_birth_date` option forwarded transparently through full-spectrum execution to the biorhythm engine (#394)

### Tests
- 14 new biorhythm validation tests covering:
  - Aesthetic cycle (43-day) at birth, quarter-period, half-period, and full-period (#407)
  - Spiritual cycle (53-day) at birth and quarter-period (#407)
  - Percentage mapping at known sine values (#407)
  - Compatibility cosine formula, same-birthday, full-period, overall mean, and range (#408)
  - `ConsciousnessEngine` contract: `engine_id`, `required_phase=0`, `validate` accepts own output (#410)
- 6 new E2E integration tests in `noesis-integration`:
  - `daily-practice` biorhythm output with all 4 engines (#416)
  - `full-spectrum` biorhythm output fields and compatibility block (#417)

### Benchmarks
- New criterion benchmark groups added to `engine-biorhythm`:
  - `biorhythm_7day_forecast` — full calculate with 7-day forecast (target: < 1 ms) (#409)
  - `biorhythm_compatibility` — two-person compatibility calculation (target: < 500 µs) (#409)

### Documentation
- `docs/portal/docs/engines/biorhythm.md` updated with:
  - `options` table covering `forecast_days` and `partner_birth_date` (#395)
  - Full response example with secondary cycles and compatibility block (#395)
  - Per-field descriptions for primary cycles, secondary cycles, composite scores, and compatibility (#395)
  - Compatibility score formula and interpretation guide (#395)



### Added
- Consciousness level auto-promotion docs with reading-count thresholds and XP accrual notes in [authentication.md](docs/api/authentication.md).
- API surface docs for `GET /api/v1/status` in [docs/api/README.md](docs/api/README.md).

### Fixed
- Corrected workflow docs to match runtime: `birth-blueprint` uses `numerology + human-design + gene-keys`.
- Corrected engine `required_phase` values in [docs/api/engines.md](docs/api/engines.md) to match current engine implementations.
- Updated stale `noesis-bridge` unit tests for TS engine phase values (`i-ching`, `sacred-geometry`, `sigil-forge`).

## [3.0.0] - 2026-02-16

### Added

**noesis-sdk Crate (P0 Foundation)**
- `NoesisClient` — HTTP client for all 16 engines and 6 workflows
- `LocalProfile` — JSON profile persistence at `~/.noesis/profile.json`
- `KeychainStore` — macOS Keychain API key storage via `keyring` crate
- `MarkdownRenderer` — Markdown/JSON/Text report rendering with phase indicators
- `Config` — TOML + environment variable configuration with builder pattern
- 27 unit tests passing

**noesis-tui Crate (P1 Terminal TUI)**
- Full Ratatui 0.29 interactive terminal interface (3,300+ lines, 18 files)
- 7 screens: Welcome, Onboarding (8-step wizard), Engine Picker (16 engines), Workflow Picker (6 workflows), Result Display, History Browser, Profile Editor
- 3 widgets: Help overlay, error bar, spinner
- Type-to-filter with `/` activation mode for engine and workflow pickers
- Styled Markdown rendering with phase dots, consciousness levels, witness prompts
- Export to Markdown (`e`) and JSON (`J`) from result display
- Scroll position indicator and re-run keybind (`r`)
- API key management via keychain in profile editor
- Connection status indicator and version display on welcome screen
- Tracing logs to `~/.noesis/logs/tui.log`

**UX Gap Analysis Fixes (18 issues resolved)**
- C1: Help menu item now toggles help overlay (was navigating to self)
- C2: `q` shortcut now properly quits via `should_quit` flag
- C3: Engine/workflow errors surfaced to user via `ShowError` action
- M1: Profile/client null guards show helpful error messages
- M2: History Enter key opens selected reading in result display
- M3: `/` enters explicit filter mode, j/k safe for navigation
- M4: API key field added to profile editor with keychain integration
- M5: Workflow picker now has filter support matching engine picker
- M6: JSON export footer label corrected to show `J` (Shift+J)
- Plus 8 minor fixes: shared `format_name` utility, error bar positioning, spinner dead-code suppression, version display, connection indicator, scroll position, re-run keybind, edit buffer cleanup

- OpenClaw integration guide and LLM/agent guide for Noesis APIs
- OpenAPI spec refreshed to match current routes, headers, and schemas

### Changed
- API docs aligned with unified `EngineInput` schema and live endpoints
- API keys treated as unique user identities; profile auto-population from `birth_data`
- Philosophy-first messaging realignment across README + docs tiers (user-facing, platform, and operational intros)
- Engine/workflow framing normalized to mirrors/synthesis language where conceptual
- Canonical domain policy standardized (`selemene.tryambakam.space`, `tryambakam.space`, `1319.tryambakam.space`)

### Documentation QA Artifacts
- `docs/DOCS_CONSISTENCY_CHECKLIST_2026-02-16.md`
- `docs/DOCS_LINK_MAP_2026-02-16.md`
- `docs/DOCS_VOCAB_LINT_REPORT_2026-02-16.md`
- `docs/IMAGE_PLACEMENT_STRATEGY_2026-02-16.md`
- `docs/DOCS_EXTERNAL_LINK_AUDIT_2026-02-16.md`
- `docs/DOCS_CONSISTENCY_SIGNOFF_2026-02-16.md`

### Fixed
- Documentation references to legacy endpoints and auth headers

## [2.3.0] - 2026-02-10

### Added
- Universal Agent Bridge — Python generators for Claude, OpenAI, LangChain tool definitions from OpenAPI specs
- `@selemene/bridge` CLI — interactive TypeScript CLI (`npx @selemene/bridge init`) for zero-Python tool generation
- Universal Tool Server (FastAPI/MCP-compatible) scaffold
- Cron job scaffolds (daily witness, hourly panchanga)
- `llms.txt` and `.well-known/agent.json` for AI agent discovery (llms.txt spec + Google A2A protocol)

### Fixed
- Sprint 1 Aleph Launch — 5 P0 bug fixes + assessment tasks

### Changed
- Official domain `selemene.tryambakam.space` patched into all docs and scripts
- MVP task tracking (22 tasks marked done)

---

## [2.1.0] - 2026-02-09

### Added

#### Phase 10: FreeAstrologyAPI Integration (18 tasks completed)

**noesis-vedic-api Crate**
- FreeAstrologyAPI.com integration for high-accuracy Vedic astrology calculations
- `VedicApiService` as the unified entry point with metrics, fallback, and resilience
- `CachedVedicClient` with LRU caching and daily rate limit tracking (50/day)
- Complete Panchang support: Tithi, Nakshatra, Yoga, Karana, Vara, Muhurtas, Hora, Choghadiya
- Vimshottari Dasha at all 4 levels (Maha, Antar, Pratyantar, Sookshma)
- Birth Chart (Rashi D1) and Navamsa Chart (D9)
- Advanced modules: Yogas, Shadbala, Ashtakavarga, Transits, Eclipses, Festivals

**Test Infrastructure (174 tests)**
- Comprehensive test mocks (37 tests) for CI/CD without API keys
- Validation tests (51 tests) against JHora, Swiss Ephemeris, and Shesh's birth profile
- Integration tests (86 tests) covering end-to-end flows, error handling, and resilience

**Fallback and Resilience (FAPI-098, FAPI-105)**
- Automatic native calculation fallback when API is unavailable
- `FallbackCalculator` for approximate Panchang, Dasha, and Birth Chart
- `RateLimitHandler` for HTTP 429 responses with exponential backoff
- Retry-After header support with configurable delay cap (60s max)
- Circuit breaker pattern to prevent cascading failures

**Metrics and Monitoring (FAPI-099)**
- Prometheus-compatible metrics export (11 metric families)
- API call counts, cache hit/miss ratios, response time histograms
- Error counts by type, fallback trigger counts by reason
- JSON summary export for logging and health checks

**Rate Limit Handling (FAPI-105)**
- Client-side daily quota tracking (50 calls/day with 5-request safety buffer)
- Server-side 429 handling with exponential backoff (1s, 2s, 4s... up to 60s)
- Retry-After header respected when present

**Docker and Deployment (FAPI-103, FAPI-104)**
- Docker configuration for Railway deployment (`Dockerfile.prod`, `railway.toml`)
- Health check endpoint support (`/health/live`)
- Environment variable configuration for all API settings

**Batch and Versioning (FAPI-106, FAPI-107)**
- Batch Panchang request support via `batch_panchang()`
- API version routing with deprecation headers (`X-API-Version`, `Sunset-Notice`)

**Documentation**
- Comprehensive README for noesis-vedic-api crate
- Migration guide: Native engines to FreeAstrologyAPI (`docs/MIGRATION_TO_FREE_ASTROLOGY_API.md`)
- Internal migration guide: v1 (VedicApiClient) to v2 (VedicApiService) (`MIGRATION.md`)

### Changed
- `noesis-vedic-api` version bumped to 0.1.0 (initial release of crate)

### Migration
- See [Migration Guide](docs/MIGRATION_TO_FREE_ASTROLOGY_API.md) for migrating from native engines
- See [crates/noesis-vedic-api/MIGRATION.md](crates/noesis-vedic-api/MIGRATION.md) for v1-to-v2 internal migration

---

## [2.0.0] - 2026-02-01

### Added

#### Wave 2 - Consciousness Engines Complete

**New Rust Engines (3)**
- `engine-vedic-clock` - TCM organ clock + Ayurvedic dosha timing
- `engine-biofield` - Chakra energy readings (stub with mock data)
- `engine-face-reading` - Physiognomy analysis (stub with mock data)

**New TypeScript Engines (5)**
- `tarot` - 78-card Rider-Waite-Smith deck, 5 spread types
- `i-ching` - 64 hexagrams with changing lines and nuclear hexagrams
- `enneagram` - 9 types with wings, integration/disintegration paths
- `sacred-geometry` - Geometric form meditation prompts (stub)
- `sigil-forge` - Intent-based sigil generation (stub)

**New Workflows (6)**
- `birth-blueprint` - Natal life analysis (Numerology + HD + Vimshottari)
- `daily-practice` - Daily timing optimization (Panchanga + VedicClock + Biorhythm)
- `decision-support` - Multi-perspective guidance (Tarot + I-Ching + HD)
- `self-inquiry` - Shadow work (Gene Keys + Enneagram)
- `creative-expression` - Generative guidance (Sigil Forge + Sacred Geometry)
- `full-spectrum` - Complete portrait (all 14 engines)

**Infrastructure**
- `noesis-orchestrator` - Parallel workflow execution with theme detection
- `noesis-bridge` - HTTP bridge for Rust↔TypeScript communication
- Docker production image (`Dockerfile.prod`)
- Kubernetes manifests (`k8s/`)
- GitHub Actions CI/CD (`test.yml`, `deploy.yaml`)
- Prometheus alerts and Grafana dashboards
- E2E, load (k6), chaos, and security test suites

### Changed

**Human Design Engine**
- Fixed gate sequence to use Rave I-Ching Mandala (was sequential 1→64)
- Fixed design time calculation to use 88° solar arc (was 88-day offset)
- Personality Sun/Earth gates now accurate

**API**
- Added `/api/v1/engines/{engine_id}/calculate` unified endpoint
- Added `/api/v1/workflows/{workflow_id}/execute` workflow endpoint
- Response structure includes `engine_id`, `result`, `witness_prompts`

### Fixed
- Gate sequence mapping for Human Design
- Design time solar arc calculation
- Swiss Ephemeris data path auto-discovery

### Known Issues
- HD Design Sun ~6° off expected (calibration needed)
- HD Profile lines need adjustment
- Biofield and Face Reading are stub implementations

---

## [1.1.0] - 2026-01-31

### Added

#### Wave 1 Complete

**Core Engines (6)**
- `engine-panchanga` - Vedic calendar (tithi, nakshatra, yoga, karana, vara)
- `engine-numerology` - Pythagorean + Chaldean name/date reduction
- `engine-biorhythm` - Physical (23d), Emotional (28d), Intellectual (33d) cycles
- `engine-human-design` - 26 planetary activations, type/authority/profile
- `engine-gene-keys` - Shadow-Gift-Siddhi activation sequences
- `engine-vimshottari` - 120-year dasha period calculations

**Infrastructure**
- 3-layer cache (L1 memory, L2 Redis, L3 disk)
- JWT + API key authentication
- Rate limiting by tier
- Prometheus metrics

### Performance
- HD calculation: 1.31ms (76x faster than target)
- Gene Keys: 0.012ms (4166x faster than target)
- Vimshottari: <1ms (200x faster than target)

---

## [1.0.0] - 2025-08-13

### Added
- Initial Selemene Engine release
- Panchanga calculation API
- Swiss Ephemeris integration
- Basic caching

---

## Version History Summary

| Version | Date | Engines | Tests | Highlights |
|---------|------|---------|-------|------------|
| 3.0.0 | 2026-02-16 | 16 | 429+ | SDK + TUI, OpenClaw, UX gap analysis (18 fixes) |
| 2.3.0 | 2026-02-10 | 14 + API | 402+ | Agent Bridge CLI, AI discovery files, custom domain |
| 2.1.0 | 2026-02-09 | 14 + API | 402+ | FreeAstrologyAPI integration, metrics, resilience |
| 2.0.0 | 2026-02-01 | 14 | 228+ | Wave 2 complete, workflows, production ready |
| 1.1.0 | 2026-01-31 | 6 | 100+ | Wave 1 complete, all core engines |
| 1.0.0 | 2025-08-13 | 1 | 20+ | Initial release, Panchanga only |
