import { formatAge } from './format-age.js';

/** Formats how long ago something happened, both times in unix seconds. */
export const formatSince = (time: number, now: number) => {
  const minutes = Math.floor(Math.max(now - time, 0) / 60);
  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes} min ago`;
  if (minutes < 24 * 60) return `${Math.floor(minutes / 60)} h ago`;

  return formatAge(time, now);
};
