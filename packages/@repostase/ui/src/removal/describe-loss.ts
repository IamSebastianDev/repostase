import type { Loss } from './removal-preview.js';

// Enough names to recognise what is meant, without filling the window.
const named = 5;

const counted = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;
const listed = (paths: readonly string[]) => {
  const rest = paths.length - named;
  return `${paths.slice(0, named).join(', ')}${rest > 0 ? ` and ${rest} more` : ''}`;
};

const nestedWork = {
  uncommitted: 'uncommitted files',
  stash: 'stashes',
  unpushed: 'unpushed commits',
  unreadable: 'git could not read it',
} as const;

type Descriptions = { [Kind in Loss['kind']]: (loss: Extract<Loss, { kind: Kind }>) => string };

const descriptions: Descriptions = {
  uncommitted: ({ files }) => counted(files, 'uncommitted file', 'uncommitted files'),
  unpushed: ({ commits }) => counted(commits, 'unpushed commit', 'unpushed commits'),
  stashes: ({ count }) => counted(count, 'stash', 'stashes'),
  noRemote: () => 'No remote: the git history is only here',
  ignored: ({ paths }) => `Ignored files: ${listed(paths)}`,
  repository: ({ path, work }) => `Repository ${path}: ${nestedWork[work]}`,
  worktree: ({ path }) => `Worktree ${path} will stop working`,
  unreadable: () => 'Git could not read this repository',
};

/** Puts a loss into words. */
export const describeLoss = (loss: Loss) =>
  // TypeScript cannot tell that the entry picked by kind takes that very loss.
  (descriptions[loss.kind] as (loss: Loss) => string)(loss);
