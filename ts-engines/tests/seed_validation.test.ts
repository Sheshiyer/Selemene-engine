/**
 * Seed validation across the seeded TypeScript engines.
 *
 * Every seeded engine shares one rule (assertValidSeed): a seed, when given,
 * must be a nonnegative safe integer. SeededRandom converts the seed with
 * BigInt(), which throws for non-integer and non-finite numbers (once a 500),
 * silently wraps negative integers modulo 2^64, and receives integers above
 * Number.MAX_SAFE_INTEGER already rounded by JSON parsing. The sidecar's route
 * schema only checks that `seed` is a number, so all of these must be rejected
 * up front with INVALID_SEED.
 */
import { describe, expect, it } from 'bun:test'
import { EnneagramEngine } from '../src/engines/enneagram'
import { IChingEngine } from '../src/engines/i-ching'
import { SacredGeometryEngine } from '../src/engines/sacred-geometry'
import { SigilForgeEngine } from '../src/engines/sigil-forge'
import { TarotEngine } from '../src/engines/tarot'
import { EngineRegistry, createServer } from '../src/server'
import type { ConsciousnessEngine } from '../src/types'
import { EngineValidationError, assertValidSeed } from '../src/utils'

const ENGINES: Array<[string, ConsciousnessEngine, Record<string, unknown>]> = [
  ['tarot', new TarotEngine(), {}],
  ['i-ching', new IChingEngine(), {}],
  ['enneagram', new EnneagramEngine(), { type: 1 }],
  ['sacred-geometry', new SacredGeometryEngine(), {}],
  ['sigil-forge', new SigilForgeEngine(), { intention: 'a synthetic intention' }],
]

const INVALID_SEEDS = [
  // Non-integer and non-finite (rejected since #1577).
  1.5,
  -0.25,
  Number.NaN,
  Number.POSITIVE_INFINITY,
  Number.NEGATIVE_INFINITY,
  // Negative integers (newly rejected outside I Ching).
  -1,
  -42,
  Number.MIN_SAFE_INTEGER,
  // Integers beyond the safe range (newly rejected outside I Ching).
  Number.MAX_SAFE_INTEGER + 1,
  2 ** 64,
  1e21,
]

const VALID_SEEDS = [0, -0, 1, 42, 0xffffffff, Number.MAX_SAFE_INTEGER]

async function errorFor(
  engine: ConsciousnessEngine,
  parameters: Record<string, unknown>,
  seed: number,
) {
  try {
    await engine.calculate({ consciousness_level: 0, parameters, seed })
  } catch (error) {
    return error
  }
  return undefined
}

describe('seed validation', () => {
  for (const [id, engine, parameters] of ENGINES) {
    it(`${id} rejects seeds that are not nonnegative safe integers with INVALID_SEED`, async () => {
      for (const seed of INVALID_SEEDS) {
        const error = await errorFor(engine, parameters, seed)
        expect(error).toBeInstanceOf(EngineValidationError)
        expect((error as EngineValidationError).code).toBe('INVALID_SEED')
        expect((error as EngineValidationError).details).toEqual({ field: 'seed' })
      }
    })

    it(`${id} still accepts integer seeds and an omitted seed`, async () => {
      for (const seed of VALID_SEEDS) {
        expect(await errorFor(engine, parameters, seed)).toBeUndefined()
      }
      await engine.calculate({ consciousness_level: 0, parameters })
    })
  }

  it('assertValidSeed accepts an omitted seed', () => {
    expect(() => assertValidSeed(undefined)).not.toThrow()
  })

  it('every seeded engine agrees on which seeds are valid', async () => {
    for (const seed of [...INVALID_SEEDS, ...VALID_SEEDS]) {
      const verdicts = await Promise.all(
        ENGINES.map(
          async ([, engine, parameters]) =>
            (await errorFor(engine, parameters, seed)) === undefined,
        ),
      )
      expect(new Set(verdicts).size).toBe(1)
    }
  })

  for (const seed of [1.5, -1, 2 ** 53]) {
    it(`the sidecar answers seed ${seed} with 422 INVALID_SEED, not 500`, async () => {
      const registry = new EngineRegistry()
      registry.register(new TarotEngine())
      const app = createServer(registry)

      const response = await app.handle(
        new Request('http://localhost/engines/tarot/calculate', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ consciousness_level: 0, parameters: {}, seed }),
        }),
      )

      expect(response.status).toBe(422)
      expect(await response.json()).toMatchObject({
        error_code: 'INVALID_SEED',
        details: { field: 'seed' },
      })
    })
  }

  it('the sidecar rejects an over-range JSON integer that would round to a safe-looking value', async () => {
    const registry = new EngineRegistry()
    registry.register(new TarotEngine())
    const app = createServer(registry)

    const response = await app.handle(
      new Request('http://localhost/engines/tarot/calculate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        // 9007199254740993 parses to 9007199254740992 before validation runs.
        body: '{"consciousness_level":0,"parameters":{},"seed":9007199254740993}',
      }),
    )

    expect(response.status).toBe(422)
    expect(await response.json()).toMatchObject({
      error_code: 'INVALID_SEED',
      details: { field: 'seed' },
    })
  })
})
