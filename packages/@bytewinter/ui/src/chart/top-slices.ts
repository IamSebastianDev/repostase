import type { Slice, Slot } from './slice.js';

// More colours than this stop being told apart, so the tail is added up.
const named: readonly Slot[] = [1, 2, 3, 4, 5];

type Entry = Pick<Slice, 'label' | 'value' | 'onClick'>;

/** The largest entries as slices of their own, and the rest as one. */
export const topSlices = (entries: readonly Entry[], format: (value: number) => string): Slice[] => {
  const sorted = entries.filter(({ value }) => value > 0).toSorted((a, b) => b.value - a.value);
  const top = named.slice(0, sorted.length).map((slot, index) => ({ ...sorted[index]!, slot }));
  const rest = sorted.slice(named.length).reduce((sum, { value }) => sum + value, 0);
  const other = rest > 0 ? [{ slot: 'other' as const, label: 'Other', value: rest }] : [];

  return [...top, ...other].map((slice) => ({ ...slice, display: format(slice.value) }));
};
