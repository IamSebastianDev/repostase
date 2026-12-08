import type { SweepPlan } from '../../src/review/sweep-plan.js';

export const day = 24 * 60 * 60;
export const now = 1_800_000_000;

export const plan: SweepPlan = {
  items: [
    {
      path: '/code/atlas',
      lastActivity: now - 90 * day,
      artifacts: [
        { path: 'target', ecosystem: 'rust', bytes: 3_000_000_000 },
        { path: 'web/node_modules', ecosystem: 'node', bytes: 500_000_000 },
      ],
      bytes: 3_500_000_000,
      keptUncommittedFiles: 2,
      active: false,
    },
    {
      path: '/code/beacon',
      lastActivity: now - 40 * day,
      artifacts: [{ path: 'dist', ecosystem: 'node', bytes: 200_000_000 }],
      bytes: 200_000_000,
      keptUncommittedFiles: 0,
      active: false,
    },
  ],
  active: [
    {
      path: '/code/current',
      lastActivity: now - day,
      artifacts: [{ path: 'target', ecosystem: 'rust', bytes: 800_000_000 }],
      bytes: 800_000_000,
      keptUncommittedFiles: 0,
      active: true,
    },
  ],
  skipped: [
    { path: '/code/compiling', reason: 'building', bytes: 1_000 },
    { path: '/code/favourite', reason: 'pinned', bytes: 1_000 },
  ],
  kept: [
    {
      repo: '/code/cedar',
      artifact: {
        path: '.build',
        bytes: 70_000_000,
        reason: { kind: 'localWork', repository: '.build/checkouts/lib', work: 'unpushed' },
      },
    },
    {
      repo: '/code/delta',
      artifact: {
        path: 'node_modules',
        bytes: 40_000_000,
        reason: { kind: 'noPermission', path: '/code/delta/node_modules/cache' },
      },
    },
  ],
};
