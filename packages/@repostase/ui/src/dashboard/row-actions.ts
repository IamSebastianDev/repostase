/** What can be done with a single repository. */
export type RowActions = {
  readonly onOpen: (repo: string) => void;
  readonly onSweep: (repo: string) => void;
  readonly onRestore: (repo: string) => void;
  readonly onPin: (repo: string, pinned: boolean) => void;
  /** Asks to delete the whole repository. */
  readonly onDelete: (repo: string) => void;
};
