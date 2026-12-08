// Mirrors what the core serializes. Times are unix seconds, sizes are bytes.

export type DetailLanguage = {
  readonly name: string;
  readonly files: number;
  /** Lines of code, without comments and blanks. */
  readonly lines: number;
  /** `null` until a scan has counted them. */
  readonly comments: number | null;
  readonly blanks: number | null;
};

export type DetailArtifact = {
  readonly path: string;
  readonly ecosystem: string;
  readonly bytes: number;
};

/** What a scan knows about one repository beyond what the list shows. */
export type RepoDetail = {
  readonly lastCommit: number | null;
  readonly commits: number;
  readonly branches: number;
  readonly uncommittedFiles: number;
  readonly unpushed: boolean;
  /** Most lines first. */
  readonly languages: readonly DetailLanguage[];
  /** Largest first. */
  readonly artifacts: readonly DetailArtifact[];
};
