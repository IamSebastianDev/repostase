import type { Overview } from '@bytewinter/ui';
import { grain, readonly } from '@grainular/grains';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

type TrayView = {
  readonly overview: Overview | null;
  readonly now: number;
  readonly status: string | null;
  readonly busy: boolean;
};

const view = grain<TrayView>({ overview: null, now: 0, status: null, busy: false });

const refresh = async () => {
  const overview = await invoke<Overview | null>('overview');
  view.update((current) => ({ ...current, overview, now: Math.floor(Date.now() / 1000) }));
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
  review: () => void invoke('open_dashboard', { review: true }),
  open: () => void invoke('open_dashboard', { review: false }),
  quit: () => void invoke('quit'),
};
