// ─── Integrated Reading Orchestrator ─────────────────────────────────
// Multi-pass reading orchestrator driven by a parsed mode document.

import type { ParsedModeDoc, RegisterBand, SelemeneEngineOutput } from '../index.js';
import { getPassTemplate, getTargetWordsForRegister, summarizeLessons } from '../modes/parser.js';
import { auditSectionOutput } from './rubric.js';
import { extractReportPatterns } from '../patterns/extractor.js';
import type { ExtractedPattern } from '../patterns/types.js';
import type { PatternVectorRetriever, RetrievedPattern } from '../patterns/retrieval.js';
import { renderRetrievedPatternsForPrompt } from '../patterns/retrieval.js';
import { renderFolioRelationshipHeader } from './folio-header.js';
import { formatEngineResultsForPrompt, formatEngineResultsForSubjects } from './engine-formatter.js';
import { buildEngineFactsBlock } from './engine-facts.js';
import { JEV_ACT_THRESHOLD, type JevPassGate, type JevPassReceipt, type JevRetryRecord } from '../jev/pass-gate.js';

export interface OrchestratorInput {
  subjectNames: string[];
  engineResultsBySubject: SelemeneEngineOutput[][];
  consciousnessLevel: number;
  retriever?: PatternVectorRetriever;
  retrievalQuery?: string;
  retrievalFilters?: import('../patterns/retrieval.js').RetrievalFilters;
  // additive for matrix / relationship / language
  subjectRoles?: Array<{ role: string; label?: string; name: string }>;
  relationshipContext?: { type: string; mapping_goal: string; sensitivity_level: 'low' | 'medium' | 'high' };
  language?: string;
}

export type RubricGate = 'pass' | 'warn' | 'fail';

export interface SectionRubric {
  section_id: string;
  title: string;
  target_words: number;
  actual_words: number;
  word_count_fit: RubricGate;
  word_count_ratio: number;
  deterministic_fact_count: number;
  deterministic_fact_gate: RubricGate;
  integrated_layer_count: number;
  integrated_layering_gate: RubricGate;
  guardrail_gate: 'pass' | 'fail';
  guardrail_violations: string[];
  model_requested: string;
  model_used: string;
  latency_ms: number;
  chart_fidelity_score?: number;
  chart_fidelity_details?: string[];
  // Gates that runFinalVerification blocks on; set by auditSectionOutput.
  placeholder_gate?: 'pass' | 'fail';
  chart_fidelity_gate?: 'pass' | 'warn' | 'fail';
  /** Deterministic anchor-precedence contradiction check (Lagna / AK / DK). */
  anchor_contradiction_gate?: 'pass' | 'fail';
  /** Specific anchor contradictions detected when anchor_contradiction_gate === 'fail'. */
  anchor_contradictions?: string[];
  /** Deterministic leakage-gate outcome for the section's PUBLIC content. */
  leakage_gate?: 'pass' | 'fail';
  /** Compact list of block-severity leakage matches, one per line. */
  leakage_violations?: string[];
}

export interface PassResult {
  id: string;
  title: string;
  output: string;
  rubric: SectionRubric;
  /** Present when a Jev pass gate was configured (shadow or active). */
  jev?: JevPassReceipt;
}

export interface OrchestratorOutput {
  mode: string;
  subject_names: string[];
  register: RegisterBand;
  relationship_header?: string;
  passes: PassResult[];
  assembled: string;
  patterns: ExtractedPattern[];
  retrieved_patterns?: RetrievedPattern[];
  /** One receipt per pass when a Jev gate ran; absent otherwise. */
  jev_receipts?: JevPassReceipt[];
}

export interface LlmCall {
  (system: string, user: string, options: { max_tokens: number }): Promise<string>;
}

export interface OrchestratorOptions {
  mode: ParsedModeDoc;
  llm: LlmCall;
  retriever?: PatternVectorRetriever;
  /** Optional typed-judgment gate (TypeSafe Jev). Shadow mode records only. */
  jevGate?: JevPassGate;
  /** Retry a pass when Jev confidently fails guardrail or framing. Default 0 (record only). */
  jevRetry?: { maxRetries: number };
}

/**
 * Witness voice rules appended to every system prompt. Phrases listed under "avoid" were the
 * sentences Jev flagged as predictive across the 2026-09-27 all-modes matrix.
 */
export const VOICE_RULES: Record<'descriptive' | 'forecast-allowed', string> = {
  descriptive: `Witness voice: describe what is present in the charts and how the patterns sit together. State facts and open questions.
Avoid forecasting verbs and promissory phrasing: "will", "likely", "success emerges", "ensures", "creates potential for", "positions for", "supports future", "suggests that ... will", "over the coming years".
Prefer: "is present", "shows", "sits alongside", "the pattern appears as", "one open question is".`,
  'forecast-allowed': `Witness voice for a timed reading: dated planetary periods may be described with their themes as tendencies and invitations.
Never guarantee, promise, diagnose, or state certainty about money, marriage, children, health, or life events. Avoid "will bring", "ensures", "optimal conditions for", "major expansion", "guaranteed".
Prefer: "this period tends to emphasise", "an invitation toward", "the chart holds", "one way this may express".`,
};

/**
 * Dimension-aware revision acceptance for the Jev retry loop:
 * (a) Accept when a revision clears an active block without introducing another.
 * (b) Accept when a revision improves the failed/weakest safety dimension
 *     (`guardrail_clean` or `relationship_framing_ok`) without regressing the
 *     other passing dimension below threshold or by more than 0.02.
 */
export function shouldAcceptJevRevision(
  current: JevPassReceipt | undefined,
  candidate: JevPassReceipt | undefined,
): boolean {
  if (!current || !candidate) return false;
  if (current.status !== 'judged' || candidate.status !== 'judged') return false;
  if (!current.answers || !candidate.answers || !current.verdicts || !candidate.verdicts) return false;

  // Never accept a revision that introduces a new block.
  if (!current.blocked && candidate.blocked) return false;
  // (a) Clearing an active block is always an accepted improvement.
  if (current.blocked && !candidate.blocked) return true;

  const curG = current.answers.guardrail_clean;
  const curF = current.answers.relationship_framing_ok;
  const candG = candidate.answers.guardrail_clean;
  const candF = candidate.answers.relationship_framing_ok;

  const guardrailFailed = current.verdicts.guardrail === 'fail';
  const framingFailed = current.verdicts.framing === 'fail';
  const noRegression = (curVal: number, candVal: number): boolean => {
    if (candVal < curVal - 0.02) return false;
    if (curVal >= JEV_ACT_THRESHOLD && candVal < JEV_ACT_THRESHOLD) return false;
    return true;
  };

  if (guardrailFailed && !framingFailed) {
    return candG > curG && noRegression(curF, candF);
  }
  if (framingFailed && !guardrailFailed) {
    return candF > curF && noRegression(curG, candG);
  }
  // Both failed (or weakest dimension improved): require improvement on at least
  // one safety dimension without regressing the other by > 0.02.
  const improvedEither = candG > curG || candF > curF;
  return improvedEither && noRegression(curG, candG) && noRegression(curF, candF);
}

function resolveRegister(level: number): RegisterBand {
  return level <= 3 ? 'l1_l3' : 'l4_l5';
}

function resolveTargetWords(doc: ParsedModeDoc, register: RegisterBand, passId?: string): { min: number; max: number } {
  const variant = doc.frontmatter.register_variants?.[register];
  const base = variant?.target_words ?? doc.frontmatter.target_words;
  if (!passId) return base;
  const pass = doc.frontmatter.pass_plan.find((p) => p.id === passId);
  if (!pass) return base;
  // If the variant overrides this pass, use a tight range around the pass target.
  const override = variant?.overrides?.find((o) => o.pass_id === passId);
  if (override) {
    return { min: Math.round(pass.target_words * 0.9), max: pass.target_words };
  }
  return { min: Math.round(pass.target_words * 0.9), max: pass.target_words };
}

export class IntegratedReadingOrchestrator {
  private mode: ParsedModeDoc;
  private llm: LlmCall;
  private retriever?: PatternVectorRetriever;
  private jevGate?: JevPassGate;
  private jevMaxRetries: number;

  constructor(opts: OrchestratorOptions) {
    this.mode = opts.mode;
    this.llm = opts.llm;
    this.retriever = opts.retriever;
    this.jevGate = opts.jevGate;
    this.jevMaxRetries = opts.jevRetry?.maxRetries ?? 0;
  }

  async run(input: OrchestratorInput): Promise<OrchestratorOutput> {
    const register = resolveRegister(input.consciousnessLevel);
    const passOutputs: PassResult[] = [];
    let assembled = '';

    const relationship_header = input.relationshipContext
      ? renderFolioRelationshipHeader({
          subjectRoles: (input.subjectRoles || []).map(r => ({ role: r.role, name: r.name, label: r.label })),
          relationshipContext: input.relationshipContext,
          language: input.language,
        })
      : undefined;

    let retrieved: RetrievedPattern[] = [];
    const effectiveRetriever = input.retriever ?? this.retriever;
    if (effectiveRetriever && input.retrievalQuery) {
      try {
        retrieved = await effectiveRetriever.retrieveSimilar(
          input.retrievalQuery,
          input.retrievalFilters,
          5,
        );
      } catch {
        retrieved = [];
      }
    }
    const retrievedBlock = renderRetrievedPatternsForPrompt(retrieved);
    const engineFacts = buildEngineFactsBlock({
      subjectNames: input.subjectNames,
      subjectRoles: input.subjectRoles,
      engineResultsBySubject: input.engineResultsBySubject,
    });
    const allEngineResults = input.engineResultsBySubject.flat();
    const lessonsBlock = summarizeLessons(this.mode.lessons, 5);

    for (const pass of this.mode.frontmatter.pass_plan) {
      const prior = assembled.slice(-4000);
      const templateContent = getPassTemplate(this.mode, pass.id, register);
      const hasFactsPlaceholder = /\{\{engine_facts\}\}/.test(templateContent);
      const hasMandatesPlaceholder = /\{\{bridge_mandates\}\}/.test(templateContent);
      const rendered = this.renderPassTemplate(templateContent, pass, input, prior, register, engineFacts);
      let basePrompt = hasFactsPlaceholder
        ? rendered
        : `${rendered}\n\n## Engine facts (deterministic, per subject)\n${engineFacts}`;
      if (!hasMandatesPlaceholder && this.mode.frontmatter.bridge_mandates.length) {
        basePrompt += `\n\n## Mandatory mode contracts\n${this.mode.frontmatter.bridge_mandates.map((m) => `- ${m}`).join('\n')}`;
      }
      if (!/\{\{lessons_summary\}\}/.test(templateContent) && lessonsBlock) {
        basePrompt = `${basePrompt}\n\n${lessonsBlock}`;
      }
      const prompt = retrievedBlock ? `${basePrompt}\n\n${retrievedBlock}` : basePrompt;
      const system = this.buildSystemPrompt(pass, input, register);
      const { max } = resolveTargetWords(this.mode, register, pass.id);
      const model = pass.model ?? 'tier-default';
      const guardrailPolicy = this.mode.frontmatter.jev_guardrail ?? 'descriptive';

      const judgeInput = (output: string, rubric: SectionRubric) => ({
        passId: pass.id,
        passTitle: pass.title,
        output,
        register,
        relationshipType: input.relationshipContext?.type,
        subjectNames: input.subjectNames,
        engineFacts,
        rubric,
        guardrailPolicy,
      });

      const produce = async (userPrompt: string) => {
        const started = Date.now();
        const generated = await this.llm(system, userPrompt, { max_tokens: Math.max(4096, Math.round(max * 10)) });
        const output = generated
          .replace(/\n(?:\s*\n)*\s*(?:\*\*)?(?:Word count|Nombre de mots)(?:\*\*)?\s*:?\s*\d+\s*$/i, '')
          .replace(/\n(?:\s*\n)*\s*(?:—|–|-){1,3}\s*(?:Fin de la passe|Fin de section|End of pass|End of section|Pass complete)\s*(?:—|–|-){1,3}\s*$/i, '')
          .replace(/\n(?:\s*\n)*\s*(?:—|–|-){1,3}\s*(?:Jev|Jev verdict|Reviewed by Jev)\s*$/i, '')
          .trimEnd();
        const rubric = auditSectionOutput({
          sectionId: pass.id,
          title: pass.title,
          targetWords: pass.target_words,
          output,
          modelRequested: model,
          modelUsed: model,
          latencyMs: Date.now() - started,
          engineResults: allEngineResults,
          engineResultsBySubject: input.engineResultsBySubject.map((engines, i) => ({
            subject: input.subjectNames[i] ?? `Subject ${i + 1}`,
            engines,
          })),
          subjectNames: input.subjectNames,
          relationshipType: input.relationshipContext?.type,
        });
        const jev = this.jevGate && this.jevGate.mode !== 'off' ? await this.jevGate.judge(judgeInput(output, rubric)) : undefined;
        return { output, rubric, jev };
      };

      let best = await produce(prompt);
      const history: JevRetryRecord[] = [];
      const originalGuardrail = best.jev?.answers?.guardrail_clean;
      const needsRetry = (r?: JevPassReceipt) =>
        !!r && r.status === 'judged' && (r.verdicts?.guardrail === 'fail' || r.verdicts?.framing === 'fail');

      for (let attempt = 1; attempt <= this.jevMaxRetries && needsRetry(best.jev); attempt++) {
        const flagged = await this.jevGate!.flagSentences(best.output, guardrailPolicy);
        const revisionPrompt = `${prompt}

## Revision required (attempt ${attempt})
A typed judge rated the previous draft as predictive or off-frame (guardrail_clean=${best.jev!.answers!.guardrail_clean.toFixed(2)}, framing_ok=${best.jev!.answers!.relationship_framing_ok.toFixed(2)}).
${guardrailPolicy === 'forecast-allowed'
  ? 'Rewrite the whole section so every dated period is a tendency or invitation, never a guarantee, certainty, diagnosis, or promise. Keep every engine fact and the section length.'
  : 'Rewrite the whole section as descriptive pattern witness for the declared relationship type. No forecasts, guarantees, "will", "likely", "ensures", "success", or promised outcomes. Keep every engine fact and the section length.'}
${flagged.length ? `Sentences to remove or reframe:\n${flagged.map((f) => `- "${f.sentence}"`).join('\n')}` : 'Reframe every sentence that states what the partnership will do or produce.'}

Previous draft:
${best.output}`;
        const candidate = await produce(revisionPrompt);
        const improved = shouldAcceptJevRevision(best.jev, candidate.jev);
        history.push({ attempt, flagged_sentences: flagged, receipt: { ...candidate.jev! }, accepted: improved });
        if (improved) best = candidate;
      }

      const passResult: PassResult = { id: pass.id, title: pass.title, output: best.output, rubric: best.rubric };
      if (best.jev) {
        passResult.jev = best.jev;
        if (history.length) {
          passResult.jev.retries = history;
          passResult.jev.chosen = history.some((h) => h.accepted) ? 'revision' : 'original';
          passResult.jev.original_guardrail_clean = originalGuardrail;
        }
      }
      passOutputs.push(passResult);
      assembled += `\n\n## ${pass.title}\n\n${best.output}`;
    }

    const patterns = extractReportPatterns({
      mode: this.mode.frontmatter.mode,
      reportLevel: (this.mode.frontmatter as any).report_level ?? 'L3',
      subjectNames: input.subjectNames,
      passes: passOutputs,
      language: input.language,
      relationship_type: input.relationshipContext?.type,
    });

    if (relationship_header) {
      assembled = `${relationship_header}\n\n${assembled}`;
    }

    const out: OrchestratorOutput = {
      mode: this.mode.frontmatter.mode,
      subject_names: input.subjectNames,
      register,
      passes: passOutputs,
      assembled: assembled.trim(),
      patterns,
    };
    if (relationship_header) (out as any).relationship_header = relationship_header;
    if (retrieved.length) out.retrieved_patterns = retrieved;
    if (this.jevGate && this.jevGate.mode !== 'off') out.jev_receipts = passOutputs.map((p) => p.jev!).filter(Boolean);
    return out;
  }

  private renderPassTemplate(
    template: string,
    pass: { id: string; title: string; target_words: number },
    input: OrchestratorInput,
    priorPass: string,
    register: RegisterBand,
    engineFacts = '',
  ): string {
    const overlaySummary = this.buildOverlaySummary();
    const bridgeMandates = this.mode.frontmatter.bridge_mandates.map((m) => `- ${m}`).join('\n');
    const lessonsSummary = summarizeLessons(this.mode.lessons, 5);
    const engineResults = input.subjectNames.length > 1
      ? formatEngineResultsForSubjects({
          subjectNames: input.subjectNames,
          subjectRoles: input.subjectRoles,
          engineResultsBySubject: input.engineResultsBySubject,
          overlayWeights: this.mode.frontmatter.engine_overlay_weights,
        })
      : formatEngineResultsForPrompt(input.engineResultsBySubject[0] ?? []);

    const subjectRolesStr = input.subjectRoles && input.subjectRoles.length > 0
      ? input.subjectRoles.map((r) => `${r.name} (${r.role}${r.label ? ` — ${r.label}` : ''})`).join(', ')
      : input.subjectNames.join(', ');

    const relationshipHeader = input.relationshipContext
      ? `${input.subjectRoles?.map((r) => r.role).join('-') || 'Relationship'} ${input.relationshipContext.type} — non-predictive pattern witness`
      : '';

    const relationshipCtxJson = input.relationshipContext ? JSON.stringify(input.relationshipContext) : '';

    return template
      .replace(/\{\{subject_names\}\}/g, input.subjectNames.join(', '))
      .replace(/\{\{subject_roles\}\}/g, subjectRolesStr)
      .replace(/\{\{relationship_header\}\}/g, relationshipHeader)
      .replace(/\{\{relationship_context\}\}/g, relationshipCtxJson)
      .replace(/\{\{mapping_goal\}\}/g, input.relationshipContext?.mapping_goal || '')
      .replace(/\{\{prior_pass\}\}/g, priorPass)
      .replace(/\{\{overlay_summary\}\}/g, overlaySummary)
      .replace(/\{\{bridge_mandates\}\}/g, bridgeMandates)
      .replace(/\{\{lessons_summary\}\}/g, lessonsSummary)
      // Function replacer: engine JSON may contain `$` sequences that string replacement would expand.
      .replace(/\{\{engine_results\}\}/g, () => engineResults)
      .replace(/\{\{engine_facts\}\}/g, () => engineFacts)
      .replace(/\{\{register\}\}/g, register)
      .replace(/\{\{pass_id\}\}/g, pass.id)
      .replace(/\{\{target_words\}\}/g, String(pass.target_words))
      .replace(/\{\{language\}\}/g, input.language ?? 'en');
  }

  private buildSystemPrompt(
    pass: { id: string; title: string; target_words: number },
    input: OrchestratorInput,
    register: RegisterBand,
  ): string {
    const { min, max } = resolveTargetWords(this.mode, register, pass.id);
    const rolesLine = input.subjectRoles && input.subjectRoles.length > 0
      ? `Subjects (roles): ${input.subjectRoles.map((r) => `${r.name}=${r.role}`).join(', ')}`
      : `Subjects: ${input.subjectNames.join(', ')}`;
    const relLine = input.relationshipContext
      ? `Relationship: type=${input.relationshipContext.type}; goal="${input.relationshipContext.mapping_goal}"; sensitivity=${input.relationshipContext.sensitivity_level}`
      : '';
    const langLine = input.language
      ? input.language.toLowerCase().startsWith('fr')
        ? 'Output language: French. Write every heading, sentence, table label, explanation, and question in French. Preserve proper names and exact chart values. Translate system names into readable terms; never expose source identifiers or internal engine labels. Do not leave English template prose untranslated.'
        : `Output language: ${input.language}. Write every heading, sentence, table label, explanation, and question in ${input.language}. Preserve proper names, source identifiers, exact engine labels, and quoted source values in their original form.`
      : '';
    const voice = VOICE_RULES[this.mode.frontmatter.jev_guardrail ?? 'descriptive'];
    return `You are writing pass "${pass.title}" (id: ${pass.id}) for the ${this.mode.frontmatter.mode} reading mode.
Register band: ${register}.
Target length: ~${pass.target_words} words (acceptable range ${min}-${max}).
${rolesLine}
${relLine}
${langLine}
${voice}
Evidence discipline: Treat the supplied per-subject engine facts and attributed source records as the complete factual boundary. Do not add Human Design mechanics, gate/channel meanings, geometry, traits, causal links, predictions, advice, or source claims from prior knowledge. State an interpretation only when the mode explicitly asks for one, label it as a symbolic framework interpretation, and keep it separate from deterministic facts. If a detail is absent or ambiguous, say it is not supplied and omit the inference.
Date discipline: Never derive a date for a somatic, biorhythm, transit, dosha, or body-related engine from birth data, capture time, the computer clock, another engine, or forecast cadence. Use only the exact date or calculation timestamp in that engine's own supplied result; identify it as a saved engine snapshot. Do not imply an undated result is current.
Depth discipline: Meet the section's purpose with source-linked explanation and non-repetitive synthesis, not filler. Mark editorial interpretation as tentative and name its exact source inputs. Keep each person's evidence attributable.
${this.mode.sections['overlay-rules'] ?? ''}`;
  }

  private buildOverlaySummary(): string {
    const weights = Object.entries(this.mode.frontmatter.engine_overlay_weights)
      .map(([k, v]) => `${k}: ${v}`)
      .join(', ');
    return `Engine weights: ${weights}; Houses: ${this.mode.frontmatter.house_overlay.join(', ')}`;
  }
}
