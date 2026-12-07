/** What the user chose, as the core stores it. */
export type Settings = {
  readonly staleAfterDays: number;
  readonly scanEveryHours: number;
  readonly mode: 'review' | 'automatic';
  readonly paused: boolean;
};
