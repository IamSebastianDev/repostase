import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { formatSince } from '../shared/format-since.js';
import { HistoryChart } from './history-chart.component.js';
import { KpiCards } from './kpi-cards.component.js';
import { LanguageList } from './language-list.component.js';
import type { Overview } from './overview.js';
import { RepoTable } from './repo-table.component.js';
import type { RowActions } from './row-actions.js';
import { SpaceBreakdown } from './space-breakdown.component.js';
import { summarize } from './summarize.js';
import '../shared/button.css';
import './dashboard.component.css';

type DashboardProps = {
  readonly overview: Overview;
  readonly now: number;
  readonly error: string | null;
  readonly onSettings: () => void;
  readonly onRescan: () => void;
  readonly onReview: () => void;
  readonly actions: RowActions;
};

/** What the chosen folders hold, and the way to sweep them. */
export const Dashboard = ({ overview, now, error, onSettings, onRescan, onReview, actions }: DashboardProps) => {
  const summary = summarize(overview);

  return html`
    <div class="dashboard">
      <header class="flex flex-wrap items-center justify-between gap-4">
        <div>
          <h2 class="m-0 text-2xl font-semibold">Overview</h2>
          <p class="text-muted mt-1 mb-0 text-sm">
            Scanning <span class="text-ink font-mono">${overview.roots.join(', ')}</span> · last scan
            ${formatSince(overview.scannedAt, now)}
          </p>
          ${error ? html`<p class="text-warning mt-1 mb-0 text-sm">${error}</p>` : null}
        </div>
        <div class="flex flex-wrap gap-3">
          <button type="button" class="button" data-part="settings" ${on('click', onSettings)}>Settings</button>
          <button type="button" class="button" data-part="rescan" ${on('click', onRescan)}>Rescan</button>
          <button type="button" class="button" data-variant="primary" data-part="review" ${on('click', onReview)}>
            Review sweep · ${formatBytes(summary.sweepable)}
          </button>
        </div>
      </header>

      ${KpiCards({ overview, summary })}

      <div class="flex flex-wrap gap-4">
        ${HistoryChart({ history: overview.history, sweeps: overview.sweeps, reclaimed: overview.reclaimedBytes })}
        <div class="dashboard-card flex min-w-0 grow basis-80 flex-col gap-3.5">
          ${SpaceBreakdown(summary.sizes)}
          <hr class="border-line m-0 w-full" />
          ${LanguageList({ languages: overview.languages, total: summary.lines })}
        </div>
      </div>

      ${RepoTable({ repos: overview.repos, now, actions })}
    </div>
  `;
};
