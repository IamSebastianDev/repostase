type NestedWork = 'uncommitted' | 'stash' | 'unpushed' | 'unreadable';

/** Something that would be gone for good with a repository. */
export type Loss =
  | { readonly kind: 'uncommitted'; readonly files: number }
  | { readonly kind: 'unpushed'; readonly commits: number }
  | { readonly kind: 'stashes'; readonly count: number }
  | { readonly kind: 'noRemote' }
  | { readonly kind: 'ignored'; readonly paths: readonly string[] }
  | { readonly kind: 'repository'; readonly path: string; readonly work: NestedWork }
  | { readonly kind: 'worktree'; readonly path: string }
  | { readonly kind: 'unreadable' };

/** What deleting a repository would do, as the core reports it. */
export type RemovalPreview = {
  readonly path: string;
  readonly bytes: number;
  readonly losses: readonly Loss[];
  /** Why it cannot be deleted. */
  readonly blocked: string | null;
};
