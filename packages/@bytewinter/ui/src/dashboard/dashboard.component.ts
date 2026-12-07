import { html, on } from '@grainular/nord';
import { formatSince } from '../shared/format-since.js';
import { Insights } from './insights.component.js';
import type { Overview } from './overview.js';
import { RepoTable } from './repo-table.component.js';
import type { RowActions } from './row-actions.js';
import { summarize } from './summarize.js';
import { SweepHero } from './sweep-hero.component.js';
import '../shared/button.css';
import '../shared/segmented.css';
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

  // Which of the two views shows is a radio group and CSS, with no state here.
  return html`
    <div class="dashboard">
      <header class="flex flex-wrap items-center justify-between gap-4">
        <p class="text-muted m-0 text-sm">
          <span class="text-ink font-mono">${overview.roots.join(', ')}</span> · scanned
          ${formatSince(overview.scannedAt, now)}
        </p>
        <div class="flex flex-wrap gap-2">
          <button type="button" class="button" data-size="small" data-part="rescan" ${on('click', onRescan)}>
            Rescan
          </button>
          <button type="button" class="button" data-size="small" data-part="settings" ${on('click', onSettings)}>
            Settings
          </button>
        </div>
      </header>
      ${error ? html`<p class="text-warning m-0 text-sm">${error}</p>` : null}
      ${SweepHero({ summary, staleAfterDays: overview.staleAfterDays, onReview })}

      <div class="segmented view-switch self-start">
        <label><input type="radio" name="dashboard-view" value="repositories" checked />Repositories</label>
        <label><input type="radio" name="dashboard-view" value="insights" />Insights</label>
      </div>

      ${RepoTable({ repos: overview.repos, roots: overview.roots, now, actions })} ${Insights({ overview, summary })}
    </div>
  `;
};
