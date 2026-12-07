import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { chartPoints } from './chart-points.js';
import type { HistoryPoint, SweepTotal } from './overview.js';
import './history-chart.component.css';

const date = new Intl.DateTimeFormat('en', { month: 'short', day: 'numeric' });
const day = (time: number) => date.format(time * 1000);

type HistoryChartProps = {
  readonly history: readonly HistoryPoint[];
  readonly sweeps: readonly SweepTotal[];
  readonly reclaimed: number;
};

const Plot = ({ history, sweeps }: Omit<HistoryChartProps, 'reclaimed'>) => {
  const { x, top, line } = chartPoints(history);
  const first = history[0]?.scannedAt ?? 0;
  const last = history.at(-1)?.scannedAt ?? 0;
  const shown = sweeps.filter((sweep) => sweep.sweptAt >= first && sweep.sweptAt <= last);

  return html`
    <div class="plot">
      <div class="scale">
        <span>${formatBytes(Math.round(top))}</span>
        <span>${formatBytes(Math.round(top / 2))}</span>
        <span>0</span>
      </div>
      <div class="area">
        <svg viewBox="0 0 100 100" preserveAspectRatio="none">
          <path class="grid-lines" d="M0 0H100M0 50H100M0 100H100" />
          <polyline class="usage" points="${line}" />
        </svg>
        ${shown.map(
          (sweep) =>
            html`<div class="sweep" style="left: ${x(sweep.sweptAt)}%">
              <span>Sweep −${formatBytes(sweep.bytes)}</span>
            </div>`,
        )}
      </div>
      <div class="dates">
        <span>${day(first)}</span>
        <span>${day(last)}</span>
      </div>
    </div>
  `;
};

/** Disk usage over time, with the sweeps marked. */
export const HistoryChart = ({ history, sweeps, reclaimed }: HistoryChartProps) => html`
  <section class="history-chart">
    <header class="flex flex-wrap items-baseline justify-between gap-3">
      <h3 class="m-0 text-sm font-semibold">Disk usage over time</h3>
      <span class="text-muted text-xs">Daily scans · total size</span>
    </header>
    ${
      history.length > 1
        ? Plot({ history, sweeps })
        : html`<p class="text-muted m-0 flex-1 text-sm">
            The line appears once there are scans on two different days.
          </p>`
    }
    <p class="text-muted m-0 text-xs" data-part="reclaimed">
      Reclaimed to date: <span class="text-ink tabular-nums">${formatBytes(reclaimed)}</span> over ${sweeps.length}
      ${sweeps.length === 1 ? 'sweep' : 'sweeps'}
    </p>
  </section>
`;
