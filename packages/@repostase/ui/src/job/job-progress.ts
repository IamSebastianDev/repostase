/** How far a long job has come, as the core reports it. */
export type JobProgress = {
  readonly done: number;
  readonly total: number;
  /** The repository just finished. */
  readonly path: string;
};
