import type { HistoryPoint } from './overview.js';

// The chart is drawn in a square of 100 by 100 and stretched to fit, so every
// position is simply a percentage.
/** Places the history on the chart. */
export const chartPoints = (history: readonly HistoryPoint[]) => {
  const start = history[0]?.scannedAt ?? 0;
  const span = Math.max((history.at(-1)?.scannedAt ?? 0) - start, 1);
  // A little headroom, so the highest point does not stick to the top.
  const top = Math.max(...history.map((point) => point.totalBytes), 1) * 1.1;

  const x = (time: number) => ((time - start) / span) * 100;
  const y = (bytes: number) => 100 - (bytes / top) * 100;
  const line = history.map((point) => `${x(point.scannedAt)},${y(point.totalBytes)}`).join(' ');

  return { x, top, line };
};
