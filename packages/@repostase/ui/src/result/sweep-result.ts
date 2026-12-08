/** What a sweep actually did, as the core reports it. */
export type SweepResult = {
  readonly removed: readonly { readonly repo: string; readonly path: string; readonly bytes: number }[];
  readonly refused: readonly { readonly path: string; readonly reason: string; readonly freed: number }[];
};
