import { grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { section } from '../rail/section.js';
import { Workspace } from '../rail/workspace.component.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatSince } from '../shared/format-since.js';
import { Insights } from './insights.component.js';
import type { Overview } from './overview.js';
import { RepoTable } from './repo-table.component.js';
import type { RowActions } from './row-actions.js';
import { StorageBar } from './storage-bar.component.js';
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
  const query = grain('');
  const search = on('input', ({ target }) => query.set((target as HTMLInputElement).value.toLowerCase()));

  // The usual layout of a desktop tool: rail, toolbar, content, status bar. Which
  // content shows is the rail's pick, set as an attribute for CSS to act on.
  const content = html`
    <div class="dashboard" data-section="${section}">
      <div class="toolbar">
        <input type="search" placeholder="Search" autocomplete="off" spellcheck="false" ${search} />
        <p class="text-muted m-0 min-w-0 flex-1 truncate text-xs">
          <span class="font-mono">${overview.roots.join(', ')}</span> · scanned ${formatSince(overview.scannedAt, now)}
        </p>
        <button type="button" class="button" data-part="rescan" ${on('click', onRescan)}>Rescan</button>
        <button type="button" class="button" data-variant="primary" data-part="review" ${on('click', onReview)}>
          Sweep <span data-part="sweepable">${formatBytes(summary.sweepable)}</span>…
        </button>
      </div>
      ${error ? html`<p class="text-warning border-line m-0 border-b px-3 py-1.5">${error}</p>` : null}

      <div class="min-h-0 flex-1 overflow-auto overscroll-none">
        ${RepoTable({ repos: overview.repos, roots: overview.roots, now, actions, query })}
        ${Insights({ overview, summary })}
      </div>

      ${StorageBar(summary)}
    </div>
  `;

  return Workspace({ repos: overview.repos, onSettings, children: content });
};
