import { html, on } from '@grainular/nord';
import { RadialChart } from '../chart/radial-chart.component.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatSince } from '../shared/format-since.js';
import { AccessNotice } from './access-notice.component.js';
import { HistoryChart } from './history-chart.component.js';
import { overviewCharts } from './overview-charts.js';
import type { Overview } from './overview.js';
import type { summarize } from './summarize.js';
import '../shared/button.css';
import './home.component.css';

type HomeProps = {
  readonly overview: Overview;
  readonly summary: ReturnType<typeof summarize>;
  readonly now: number;
  readonly onRescan: () => void;
  readonly onReview: () => void;
  readonly onOpen: (repo: string) => void;
  readonly onGrantAccess: () => void;
};

/** The start screen with the totals over all repositories. */
export const Home = (props: HomeProps) => {
  const { overview, summary, now, onRescan, onReview, onOpen, onGrantAccess } = props;
  const { roots, unreadable, history, sweeps, reclaimedBytes } = overview;

  return html`
    <div class="home">
      <header>
        <div class="min-w-0 flex-1">
          <h2>Overview</h2>
          <p class="text-muted m-0 truncate">
            <span class="font-mono">${roots.join(', ')}</span> · scanned ${formatSince(overview.scannedAt, now)}
          </p>
        </div>
        <button type="button" class="button" data-part="rescan" ${on('click', onRescan)}>Rescan</button>
        <button type="button" class="button" data-variant="primary" data-part="review" ${on('click', onReview)}>
          Sweep ${formatBytes(summary.sweepable)}…
        </button>
      </header>

      ${unreadable.length > 0 ? AccessNotice({ folders: unreadable, onGrant: onGrantAccess }) : null}

      <div class="charts">${overviewCharts(overview, summary, onOpen).map(RadialChart)}</div>

      ${HistoryChart({ history, sweeps, reclaimed: reclaimedBytes })}
    </div>
  `;
};
