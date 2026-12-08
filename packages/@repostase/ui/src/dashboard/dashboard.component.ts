import { derived } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { query } from '../rail/query.js';
import { section, type Section } from '../rail/section.js';
import { Workspace } from '../rail/workspace.component.js';
import { formatBytes } from '../shared/format-bytes.js';
import { Home } from './home.component.js';
import type { Overview } from './overview.js';
import { RepoTable } from './repo-table.component.js';
import type { RowActions } from './row-actions.js';
import { stateNames } from './state-names.js';
import { StorageBar } from './storage-bar.component.js';
import { SweepLog } from './sweep-log.component.js';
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
  readonly onGrantAccess: () => void;
  readonly actions: RowActions;
};

const titles: Record<Section, string> = {
  overview: 'Overview',
  all: 'All repositories',
  history: 'History',
  ...stateNames,
};

/** What the chosen folders hold, and the way to sweep them. */
export const Dashboard = (props: DashboardProps) => {
  const { overview, now, error, onSettings, onRescan, onReview, onGrantAccess, actions } = props;
  const summary = summarize(overview);
  const { roots, repos } = overview;

  // Which page shows is the navigation's pick, set as an attribute for CSS to act on.
  const content = html`
    <div class="dashboard" data-section="${section}">
      ${error ? html`<p class="text-warning border-line m-0 border-b px-6 py-2">${error}</p>` : null}

      <div class="home-page min-h-0 flex-1 overflow-auto overscroll-none">
        ${Home({ overview, summary, now, onRescan, onReview, onOpen: actions.onOpen, onGrantAccess })}
      </div>

      <div class="list-page flex min-h-0 flex-1 flex-col">
        <header class="flex flex-wrap items-center gap-3 px-4 py-3">
          <h2 class="m-0 flex-1 text-xl font-bold">${derived(section, (value) => titles[value])}</h2>
          <button type="button" class="button" data-variant="primary" data-part="sweep-all" ${on('click', onReview)}>
            Sweep ${formatBytes(summary.sweepable)}…
          </button>
        </header>
        <div class="min-h-0 flex-1 overflow-auto overscroll-none">
          ${RepoTable({ repos, roots, now, actions, query })}
        </div>
        <footer class="border-line border-t px-4 py-2">${StorageBar(summary)}</footer>
      </div>

      <div class="history-page min-h-0 flex-1 overflow-auto overscroll-none">
        <h2 class="m-0 px-4 py-3 text-xl font-bold">${titles.history}</h2>
        ${SweepLog({ sweeps: overview.sweeps, roots })}
      </div>
    </div>
  `;

  return Workspace({ repos, onSettings, children: content });
};
