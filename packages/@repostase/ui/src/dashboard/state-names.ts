import type { RepoState } from './overview.js';

/** What each state is called, in the order they are listed in. */
export const stateNames: Record<RepoState, string> = {
  stale: 'Stale',
  active: 'Active',
  swept: 'Swept',
  pinned: 'Pinned',
};

export const states = Object.keys(stateNames) as RepoState[];
