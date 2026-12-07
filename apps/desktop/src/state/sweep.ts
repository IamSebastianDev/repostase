import type { JobProgress, Overview, Settings, SweepPlan, SweepResult } from '@bytewinter/ui';
import { grain, readonly } from '@grainular/grains';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { restoreJob } from './restore.js';

/** A dry run as the shell hands it over. */
type Review = {
  readonly plan: SweepPlan;
  readonly roots: readonly string[];
  readonly now: number;
  readonly failures: number;
};

/** The settings as the shell hands them over. */
type SettingsPage = {
  readonly settings: Settings;
  readonly roots: readonly string[];
  readonly pins: readonly string[];
  readonly autostart: boolean;
};

/** Where the app is on the way from a folder to a finished sweep. */
export type View =
  | { readonly name: 'start'; readonly root: string | null; readonly error: string | null }
  | { readonly name: 'dashboard'; readonly overview: Overview; readonly now: number; readonly error: string | null }
  | {
      readonly name: 'settings';
      readonly page: SettingsPage;
      /** For the rail beside the settings; `null` before the first scan. */
      readonly overview: Overview | null;
      readonly error: string | null;
    }
  | { readonly name: 'scanning' }
  | { readonly name: 'review'; readonly review: Review; readonly checkActive: boolean }
  | { readonly name: 'sweeping' }
  | { readonly name: 'restoring'; readonly repo: string }
  | { readonly name: 'done'; readonly result: SweepResult };

const view = grain<View>({ name: 'start', root: null, error: null });
const progress = grain<JobProgress | null>(null);

// One listener for as long as the app runs; only one job runs at a time.
void listen<JobProgress>('progress', ({ payload }) => progress.set(payload));

// Home is the dashboard, or the start view as long as the chosen folder has never
// been scanned.
const showHome = async (error: string | null = null) => {
  const overview = await invoke<Overview | null>('overview');
  if (overview) return view.set({ name: 'dashboard', overview, now: Math.floor(Date.now() / 1000), error });

  const [root = null] = await invoke<string[]>('roots');
  view.set({ name: 'start', root, error });
};

// Every failure leads home with its message, from where the user can simply try
// again.
const orHome = (job: () => Promise<void>) => () => job().catch((error: unknown) => showHome(String(error)));

// Scanning and planning are one command, so a plan is always based on what is on
// disk right now.
const planSweep = (only: string | null = null) => {
  progress.set(null);
  view.set({ name: 'scanning' });

  return invoke<Review>('plan_sweep', { only });
};

// Naming one repository is picking it, so its review starts checked even if it is
// active. A review of everything leaves the active ones to be picked.
const review = (only: string | null = null) =>
  orHome(async () => view.set({ name: 'review', review: await planSweep(only), checkActive: only !== null }))();

const rescan = orHome(async () => {
  await planSweep();
  await showHome();
});

const sweep = (selected: string[]) =>
  orHome(async () => {
    progress.set(null);
    view.set({ name: 'sweeping' });

    const result = await invoke<SweepResult>('run_sweep', { selected });
    view.set({ name: 'done', result });
  })();

const restore = (repo: string) => {
  view.set({ name: 'restoring', repo });
  void restoreJob.run(repo);
};

const showSettings = async (error: string | null = null) => {
  const page = await invoke<SettingsPage>('get_settings');
  const overview = await invoke<Overview | null>('overview');
  view.set({ name: 'settings', page, overview, error });
};

const openSettings = orHome(showSettings);

// A refused value keeps the user on the settings, next to the reason.
const saveSettings = (settings: Settings, autostart: boolean) =>
  void invoke('update_settings', { settings, autostart }).then(
    () => back(),
    (error: unknown) => showSettings(String(error)),
  );

const pin = (repo: string, pinned: boolean, then: () => Promise<unknown>) =>
  orHome(async () => {
    await invoke('pin_repo', { repo, pinned });
    await then();
  })();

const chooseFolderInSettings = orHome(async () => {
  await invoke('choose_root');
  await showSettings();
});

const chooseFolder = orHome(async () => {
  await invoke('choose_root');
  await showHome();
});

const back = orHome(showHome);

void back();

// The menu bar popover can ask for a view, and background runs change the
// numbers. Neither may pull the window away from a job that is running in it.
const idle: readonly View['name'][] = ['start', 'dashboard', 'settings', 'done'];
const whenOn = (names: readonly View['name'][], act: () => void) => () => void (names.includes(view().name) && act());
const whenIdle = (act: () => void) => whenOn(idle, act);

void listen(
  'review-requested',
  whenIdle(() => void review()),
);
void listen(
  'settings-requested',
  whenIdle(() => void openSettings()),
);
// Only the views showing numbers are redrawn; open settings may hold edits.
void listen(
  'overview-changed',
  whenOn(['start', 'dashboard'], () => void back()),
);

/** The sweep flow: what is on screen and what can be done from there. */
export const sweepFlow = {
  view: readonly(view),
  progress,
  chooseFolder: () => void chooseFolder(),
  review: () => void review(),
  sweepRepo: (repo: string) => void review(repo),
  restore,
  openSettings: () => void openSettings(),
  saveSettings,
  chooseFolderInSettings: () => void chooseFolderInSettings(),
  pin: (repo: string, pinned: boolean) => void pin(repo, pinned, back),
  unpin: (repo: string) => void pin(repo, false, showSettings),
  rescan: () => void rescan(),
  sweep: (selected: string[]) => void sweep(selected),
  stop: () => void invoke('cancel_job'),
  back: () => void back(),
};
