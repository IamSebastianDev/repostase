import type { Overview, OverviewRepo, Sizes } from './overview.js';

const sum = (repos: readonly OverviewRepo[], value: (repo: OverviewRepo) => number) =>
  repos.reduce((total, repo) => total + value(repo), 0);

export const totalOf = ({ git, source, other, regenerable }: Sizes) => git + source + other + regenerable;

/** Adds up the figures the dashboard shows over all repositories. */
export const summarize = ({ repos }: Overview) => {
  const sizes: Sizes = {
    git: sum(repos, (repo) => repo.sizes.git),
    source: sum(repos, (repo) => repo.sizes.source),
    other: sum(repos, (repo) => repo.sizes.other),
    regenerable: sum(repos, (repo) => repo.sizes.regenerable),
  };
  const stale = repos.filter((repo) => repo.state === 'stale');

  return {
    sizes,
    total: totalOf(sizes),
    stale: stale.length,
    // What a sweep is after: build output of repositories nobody is working on.
    sweepable: sum(stale, (repo) => repo.sizes.regenerable),
    files: sum(repos, (repo) => repo.files),
    lines: sum(repos, (repo) => repo.lines),
  };
};
