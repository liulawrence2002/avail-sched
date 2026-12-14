import { describe, expect, it } from 'vitest';
import { AVAILABILITY_STATES, CYCLE_ORDER, nextWeight, STATE_META } from './availability';

describe('availability states', () => {
  it('maps every cycle weight to metadata', () => {
    for (const weight of CYCLE_ORDER) {
      expect(STATE_META[weight]).toBeDefined();
      expect(STATE_META[weight].label).toBeTruthy();
    }
  });

  it('starts untouched slots at Definitely, not Nope', () => {
    expect(nextWeight(undefined)).toBe(1.0);
  });

  it('cycles Definitely, Probably, If I must, Nope and wraps', () => {
    expect(nextWeight(1.0)).toBe(0.6);
    expect(nextWeight(0.6)).toBe(0.3);
    expect(nextWeight(0.3)).toBe(0.0);
    expect(nextWeight(0.0)).toBe(1.0);
  });

  it('keeps the API weights as the single source of truth', () => {
    expect(AVAILABILITY_STATES.map((state) => state.weight)).toEqual([1.0, 0.6, 0.3, 0.0]);
  });
});
