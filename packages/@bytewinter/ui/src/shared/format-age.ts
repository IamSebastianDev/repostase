const day = 24 * 60 * 60;

/** Formats a point in time as "today" or "N days ago", both in unix seconds. */
export const formatAge = (time: number | null, now: number) => {
  if (time === null) return 'no commits';

  // A timestamp from the future (clock drift, unpacked archives) reads as today.
  const days = Math.floor(Math.max(now - time, 0) / day);
  if (days === 0) return 'today';

  return days === 1 ? '1 day ago' : `${days} days ago`;
};
