import { html } from '@grainular/nord';
import { formatAge } from '../shared/format-age.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { splitPath } from '../shared/split-path.js';
import type { OverviewRepo, RepoState } from './overview.js';
import { SizeBar } from './size-bar.component.js';
import { totalOf } from './summarize.js';
import './repo-table.component.css';

const stateNames: Record<RepoState, string> = { active: 'Active', stale: 'Stale', pinned: 'Pinned', swept: 'Swept' };

const Row = (repo: OverviewRepo, now: number) => {
  const { folder, name } = splitPath(repo.path);

  return html`
    <tr data-repo="${repo.path}">
      <td>
        <div class="font-medium">${name}</div>
        <div class="text-muted font-mono text-xs">${folder}</div>
      </td>
      <td>${formatAge(repo.lastActivity, now)}</td>
      <td><div class="h-2 w-28">${SizeBar(repo.sizes)}</div></td>
      <td class="font-mono">${formatBytes(totalOf(repo.sizes))}</td>
      <td class="reclaimable font-mono" data-empty="${repo.sizes.regenerable === 0 || null}">
        ${formatBytes(repo.sizes.regenerable)}
      </td>
      <td class="font-mono">${formatCount(repo.files)}</td>
      <td class="font-mono">${formatCount(repo.lines)}</td>
      <td><span class="state" data-state="${repo.state}">${stateNames[repo.state]}</span></td>
    </tr>
  `;
};

/** Every repository with its figures. */
export const RepoTable = ({ repos, now }: { repos: readonly OverviewRepo[]; now: number }) => html`
  <section class="dashboard-card repo-table" data-flush>
    <header class="flex flex-wrap items-center justify-between gap-3 px-5 py-4">
      <h3>Repositories</h3>
      <span class="text-muted text-xs">Sorted by reclaimable size</span>
    </header>
    <div class="overflow-x-auto">
      <table>
        <thead>
          <tr>
            <th>Repository</th>
            <th>Last activity</th>
            <th>Size breakdown</th>
            <th>Total</th>
            <th>Reclaimable</th>
            <th>Files</th>
            <th>LOC</th>
            <th>State</th>
          </tr>
        </thead>
        <tbody>
          ${repos.map((repo) => Row(repo, now))}
        </tbody>
      </table>
    </div>
  </section>
`;
