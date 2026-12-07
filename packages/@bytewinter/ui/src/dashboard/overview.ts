// These mirror what the core serializes. Times are unix seconds, sizes are bytes.

/** Where a repository's disk usage goes. */
export type Sizes = {
  readonly git: number;
  readonly source: number;
  readonly other: number;
  readonly regenerable: number;
};

export type RepoState = 'active' | 'stale' | 'pinned' | 'swept';

export type OverviewRepo = {
  readonly path: string;
  readonly lastActivity: number | null;
  readonly sizes: Sizes;
  readonly files: number;
  readonly lines: number;
  /** Kinds of build output found, such as "Rust". */
  readonly ecosystems: readonly string[];
  readonly state: RepoState;
};

export type Language = {
  readonly name: string;
  readonly lines: number;
};

export type HistoryPoint = {
  readonly scannedAt: number;
  readonly totalBytes: number;
};

export type SweptFolder = {
  readonly repo: string;
  /** Relative to the repository. */
  readonly path: string;
  readonly bytes: number;
};

export type SweepTotal = {
  readonly sweptAt: number;
  readonly bytes: number;
  /** Largest first. */
  readonly folders: readonly SweptFolder[];
};

/** The chosen folders as they were last scanned. */
export type Overview = {
  readonly roots: readonly string[];
  readonly scannedAt: number;
  readonly staleAfterDays: number;
  /** Most build output first. */
  readonly repos: readonly OverviewRepo[];
  /** Most lines first. */
  readonly languages: readonly Language[];
  /** Bytes freed by every sweep so far. */
  readonly reclaimedBytes: number;
  /** The last scan of each day, oldest first. */
  readonly history: readonly HistoryPoint[];
  readonly sweeps: readonly SweepTotal[];
  /** Folders the last scan was not allowed to read. */
  readonly unreadable: readonly string[];
};
