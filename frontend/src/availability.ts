export interface AvailabilityState {
  weight: number;
  label: string;
  glyph: string;
  cell: string;
  chip: string;
}

/// One source of truth for the four availability states, shared by the guest
/// grid, the hero demo and the legend. Weights are the API contract.
export const AVAILABILITY_STATES: readonly AvailabilityState[] = [
  { weight: 1.0, label: 'Definitely', glyph: '✓', cell: 'bg-jade/85 text-void border-jade', chip: 'text-jade' },
  { weight: 0.6, label: 'Probably', glyph: '~', cell: 'bg-jade/20 text-jade border-jade/40', chip: 'text-sapphire-bright' },
  { weight: 0.3, label: 'If I must', glyph: '…', cell: 'bg-cream/[0.08] text-cream-muted border-cream/25', chip: 'text-cream-muted' },
  { weight: 0.0, label: 'Nope', glyph: '×', cell: 'bg-ruby/20 text-crimson border-ruby/40', chip: 'text-crimson' },
];

export const STATE_META: Record<number, AvailabilityState> = Object.fromEntries(
  AVAILABILITY_STATES.map((state) => [state.weight, state]),
);

export const CYCLE_ORDER: readonly number[] = AVAILABILITY_STATES.map((state) => state.weight);

/// Untouched slots start at the friendliest answer, not at "Nope".
export function nextWeight(current: number | undefined): number {
  const index = current === undefined ? -1 : CYCLE_ORDER.indexOf(current);
  return CYCLE_ORDER[(index + 1) % CYCLE_ORDER.length];
}
