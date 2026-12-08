/** Formats how long until a time, such as "3 h 12 min", both in unix seconds. */
export const formatUntil = (time: number, now: number) => {
  const minutes = Math.ceil(Math.max(time - now, 0) / 60);
  if (minutes < 60) return `${minutes} min`;

  return `${Math.floor(minutes / 60)} h ${minutes % 60} min`;
};
