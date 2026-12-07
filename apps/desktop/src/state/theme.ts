import type { Schedule } from '@bytewinter/ui';
import { invoke } from '@tauri-apps/api/core';

/** Reads the chosen theme and hands it to the stylesheet. */
export const applyTheme = async () => {
  const { settings } = await invoke<Schedule>('get_settings');
  document.documentElement.dataset['theme'] = settings.theme;
};
