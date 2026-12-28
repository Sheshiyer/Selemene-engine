import { describe, expect, it } from 'bun:test'
import { getPraharForHour } from './wisdom'

describe('getPraharForHour', () => {
  // Eight prahars of three hours each, the first starting at 06:00
  // (the day's first prahar begins at sunrise; PRAHARS fixes that at 06:00).
  it('returns the prahar whose three-hour window holds the hour, for all 24 hours', () => {
    for (let hour = 0; hour < 24; hour++) {
      const prahar = getPraharForHour(hour)
      expect(prahar.prahar).toBe(Math.floor(((hour + 18) % 24) / 3) + 1)
      expect(hour).toBeGreaterThanOrEqual(prahar.start_hour)
      expect(hour).toBeLessThan(prahar.start_hour + 3)
    }
  })
})
