import type { JobProgress, SweepPlan, SweepResult } from '@bytewinter/ui';
import { grain, readonly } from '@grainular/grains';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

/** A dry run as the shell hands it over. */
type Review = {
  readonly plan: SweepPlan;
  readonly now: number;
  readonly failures: number;
};

/** Where the app is on the way from a folder to a finished sweep. */
export type View =
  | { readonly name: 'start'; readonly root: string | null; readonly error: string | null }
  | { readonly name: 'scanning' }
  | { readonly name: 'review'; readonly review: Review }
  | { readonly name: 'sweeping' }
  | { readonly name: 'done'; readonly result: SweepResult };

const view = grain<View>({ name: 'start', root: null, error: null });
const progress = grain<JobProgress | null>(null);

// One listener for as long as the app runs; only one job runs at a time.
void listen<JobProgress>('progress', ({ payload }) => progress.set(payload));

const showStart = async (error: string | null = null) => {
  const [root = null] = await invoke<string[]>('roots');
  view.set({ name: 'start', root, error });
};

// Every failure lands on the start view with its message, from where the user can
// simply try again.
const orStart = (job: () => Promise<void>) => () => job().catch((error: unknown) => showStart(String(error)));

const scan = orStart(async () => {
  progress.set(null);
  view.set({ name: 'scanning' });

  const review = await invoke<Review>('plan_sweep');
  view.set({ name: 'review', review });
});

const sweep = (selected: string[]) =>
  orStart(async () => {
    progress.set(null);
    view.set({ name: 'sweeping' });

    const result = await invoke<SweepResult>('run_sweep', { selected });
    view.set({ name: 'done', result });
  })();

const chooseFolder = orStart(async () => {
  await invoke('choose_root');
  await showStart();
});

void orStart(showStart)();

/** The sweep flow: what is on screen and what can be done from there. */
export const sweepFlow = {
  view: readonly(view),
  progress,
  chooseFolder: () => void chooseFolder(),
  scan: () => void scan(),
  sweep: (selected: string[]) => void sweep(selected),
  stop: () => void invoke('cancel_job'),
  back: () => void orStart(showStart)(),
};
