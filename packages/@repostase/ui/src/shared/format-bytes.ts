const units = ['B', 'KB', 'MB', 'GB', 'TB'];

/** Formats a byte count in decimal units, such as "41.8 GB". */
export const formatBytes = (bytes: number) => {
  // Decimal units, as Finder shows them and as the CLI prints them.
  const step = Math.min(Math.floor(Math.log10(Math.max(bytes, 1)) / 3), units.length - 1);
  if (step === 0) return `${bytes} B`;

  return `${(bytes / 1000 ** step).toFixed(1)} ${units[step]}`;
};
