// These mirror what the core serializes, field for field. Times are unix seconds,
// sizes are bytes.

/** A build output folder of a repository, relative to it. */
export type PlannedFolder = {
  readonly path: string;
  readonly ecosystem: string;
  readonly bytes: number;
};

/** A repository the sweep would clean. */
export type PlannedRepo = {
  readonly path: string;
  readonly lastActivity: number | null;
  readonly artifacts: readonly PlannedFolder[];
  readonly bytes: number;
  readonly keptUncommittedFiles: number;
  /** Recently worked on, so only swept when picked. */
  readonly active: boolean;
};

/** A repository the sweep leaves alone. */
export type SkippedRepo = {
  readonly path: string;
  readonly reason: 'pinned' | 'building';
  readonly bytes: number;
};

/** A folder that stays because a repository inside it holds work of its own. */
export type KeptFolder = {
  readonly repo: string;
  readonly artifact: {
    readonly path: string;
    readonly bytes: number;
    readonly repository: string;
    readonly work: 'uncommitted' | 'stash' | 'unpushed' | 'unreadable';
  };
};

/** What a sweep would do right now. */
export type SweepPlan = {
  /** The stale repositories. */
  readonly items: readonly PlannedRepo[];
  readonly active: readonly PlannedRepo[];
  readonly skipped: readonly SkippedRepo[];
  readonly kept: readonly KeptFolder[];
};
