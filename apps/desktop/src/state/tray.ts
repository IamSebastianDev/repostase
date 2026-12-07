import type { Overview, Schedule } from '@bytewinter/ui';
import { grain, readonly } from '@grainular/grains';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

type TrayView = {
  readonly overview: Overview | null;
  readonly now: number;
  readonly schedule: Schedule | null;
  readonly status: string | null;
  readonly busy: boolean;
};

const view = grain<TrayView>({ overview: null, now: 0, schedule: null, status: null, busy: false });

const refresh = async () => {
  const overview = await invoke<Overview | null>('overview');
  const schedule = await invoke<Schedule>('get_settings');
  view.update((current) => ({ ...current, overview, schedule, now: Math.floor(Date.now() / 1000) }));
};

const togglePause = async () => {
  const { schedule } = view();
  if (!schedule) return;

  const settings = { ...schedule.settings, paused: !schedule.settings.paused };
  await invoke('update_settings', { settings, autostart: null });
  await refresh();
};

const say = (status: string | null, busy: boolean) => view.update((current) => ({ ...current, status, busy }));

const sweepNow = async () => {
  say('Sweeping… a notification will tell you when it is done.', true);

  const status = await invoke('sweep_now').then(
    () => null,
    (error: unknown) => String(error),
  );
  say(status, false);
  await refresh();
};

// The popover is hidden rather than closed, so it reads the figures again each
// time it is brought up.
void getCurrentWindow().onFocusChanged(({ payload: focused }) => void (focused && refresh()));
void refresh();

/** What the menu bar popover shows and can do. */
export const trayPopover = {
  view: readonly(view),
  sweepNow: () => void sweepNow(),
  togglePause: () => void togglePause(),
  review: () => void invoke('open_dashboard', { view: 'review' }),
  settings: () => void invoke('open_dashboard', { view: 'settings' }),
  open: () => void invoke('open_dashboard', { view: null }),
  quit: () => void invoke('quit'),
};
