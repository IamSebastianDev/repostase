import type { Settings } from '../settings/settings.js';
import { formatUntil } from '../shared/format-until.js';

/** The schedule as the popover shows it. */
export type Schedule = {
  readonly settings: Settings;
  /** `null` while paused or before the first scan. */
  readonly nextRun: number | null;
};

const runs: Record<Settings['mode'], string> = { review: 'Next scan', automatic: 'Next automatic sweep' };

/** Says when the schedule acts next. */
export const scheduleLine = ({ settings, nextRun }: Schedule, now: number) => {
  if (settings.paused) return 'Schedule paused';
  if (nextRun === null) return '';

  return `${runs[settings.mode]} in ${formatUntil(nextRun, now)} · every ${settings.scanEveryHours} h`;
};
