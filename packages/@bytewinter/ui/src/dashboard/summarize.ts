import type { Overview, OverviewRepo, RepoState, Sizes } from './overview.js';

const sum = (repos: readonly OverviewRepo[], value: (repo: OverviewRepo) => number) =>
  repos.reduce((total, repo) => total + value(repo), 0);

export const totalOf = ({ git, source, other, regenerable }: Sizes) => git + source + other + regenerable;

/** Adds up the figures the dashboard shows over all repositories. */
export const summarize = ({ repos }: Overview) => {
  const outputOf = (state: RepoState) =>
    sum(
      repos.filter((repo) => repo.state === state),
      (repo) => repo.sizes.regenerable,
    );
  const total = sum(repos, (repo) => totalOf(repo.sizes));
  // What a sweep is after: build output of repositories nobody is working on.
  const sweepable = outputOf('stale');
  const inUse = outputOf('active');
  const git = sum(repos, (repo) => repo.sizes.git);
  const source = sum(repos, (repo) => repo.sizes.source);

  return {
    total,
    sweepable,
    inUse,
    git,
    source,
    // Everything that stays whatever happens, the output of pinned ones included.
    kept: total - sweepable - inUse - git - source,
    stale: repos.filter((repo) => repo.state === 'stale' && repo.sizes.regenerable > 0).length,
    files: sum(repos, (repo) => repo.files),
    lines: sum(repos, (repo) => repo.lines),
  };
};
