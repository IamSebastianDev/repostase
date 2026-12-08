/** Which of the chart colours a slice wears. */
export type Slot = 1 | 2 | 3 | 4 | 5 | 'other';

/** One part of a whole. */
export type Slice = {
  readonly slot: Slot;
  readonly label: string;
  readonly value: number;
  /** The value as people read it. */
  readonly display: string;
  /** Where its legend entry leads, if anywhere. */
  readonly onClick?: () => void;
};
