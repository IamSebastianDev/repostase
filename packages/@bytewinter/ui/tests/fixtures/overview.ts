import type { Overview, OverviewRepo, RepoState } from '../../src/dashboard/overview.js';

const repo = (name: string, state: RepoState, regenerable: number): OverviewRepo => ({
  path: `/code/${name}`,
  lastActivity: 1_790_000_000,
  sizes: { git: 1_000_000, source: 2_000_000, other: 0, regenerable },
  files: 40,
  lines: 1_200,
  ecosystems: regenerable > 0 ? ['Rust'] : [],
  state,
});

export const overview: Overview = {
  roots: ['/code'],
  scannedAt: 1_800_000_000,
  staleAfterDays: 90,
  repos: [repo('atlas', 'stale', 3_000_000_000), repo('current', 'active', 800_000_000), repo('ember', 'swept', 0)],
  languages: [{ name: 'Rust', lines: 3_600 }],
  reclaimedBytes: 12_000_000_000,
  history: [
    { scannedAt: 1_799_000_000, totalBytes: 20_000_000_000 },
    { scannedAt: 1_800_000_000, totalBytes: 8_000_000_000 },
  ],
  unreadable: [],
  sweeps: [
    {
      sweptAt: 1_799_500_000,
      bytes: 12_000_000_000,
      folders: [{ repo: '/code/ember', path: 'target', bytes: 12_000_000_000 }],
    },
  ],
};
