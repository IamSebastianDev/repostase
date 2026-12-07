import { derived, grain, type Grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { formatAge } from '../shared/format-age.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { locate } from '../shared/locate.js';
import type { OverviewRepo, RepoState } from './overview.js';
import { RowAction } from './row-action.component.js';
import type { RowActions } from './row-actions.js';
import { totalOf } from './summarize.js';
import '../shared/segmented.css';
import './repo-table.component.css';

const stateNames: Record<RepoState, string> = { stale: 'Stale', active: 'Active', swept: 'Swept', pinned: 'Pinned' };
const states = Object.keys(stateNames) as RepoState[];

type RowProps = {
  readonly repo: OverviewRepo;
  readonly roots: readonly string[];
  readonly now: number;
  readonly actions: RowActions;
  /** What the user searches for, in lower case. */
  readonly query: Grain<string>;
};

const Row = ({ repo, roots, now, actions, query }: RowProps) => {
  const { folder, name } = locate(repo.path, roots);
  const { regenerable } = repo.sizes;
  const total = totalOf(repo.sizes);
  const facts = [folder, repo.ecosystems.join(', '), `${formatCount(repo.lines)} lines`].filter(Boolean);
  const missing = derived(query, (text) => !repo.path.toLowerCase().includes(text) || null);

  return html`
    <tr data-repo="${repo.path}" data-state="${repo.state}" data-hidden="${missing}">
      <td class="name">
        <div class="truncate font-medium">${name}</div>
        <div class="text-muted flex items-center gap-2 text-xs">
          <span class="state">${stateNames[repo.state]}</span>
          <span class="truncate">${facts.join(' · ')}</span>
        </div>
      </td>
      <td class="text-muted">${formatAge(repo.lastActivity, now)}</td>
      <td class="output" data-empty="${regenerable === 0 || null}">
        <div class="font-mono">${formatBytes(regenerable)}</div>
        <div class="share"><span style="width: ${(regenerable / Math.max(total, 1)) * 100}%"></span></div>
      </td>
      <td class="text-muted text-right font-mono">${formatBytes(total)}</td>
      <td>${RowAction({ repo, actions })}</td>
    </tr>
  `;
};

// Only states that occur are offered, so no filter leads to an empty list.
const Filters = (repos: readonly OverviewRepo[]) => html`
  <div class="segmented filters">
    <label>
      <input type="radio" name="repo-filter" value="all" checked />All <span class="count">${repos.length}</span>
    </label>
    ${states
      .map((state) => ({ state, count: repos.filter((repo) => repo.state === state).length }))
      .filter(({ count }) => count > 0)
      .map(
        ({ state, count }) =>
          html`<label>
            <input type="radio" name="repo-filter" value="${state}" />${stateNames[state]}
            <span class="count">${count}</span>
          </label>`,
      )}
  </div>
`;

type RepoTableProps = {
  readonly repos: readonly OverviewRepo[];
  readonly roots: readonly string[];
  readonly now: number;
  readonly actions: RowActions;
};

/** Every repository with its figures, to filter and search. */
export const RepoTable = ({ repos, roots, now, actions }: RepoTableProps) => {
  const query = grain('');
  const search = on('input', ({ target }) => query.set((target as HTMLInputElement).value.toLowerCase()));

  return html`
    <section class="dashboard-card repo-table" data-flush>
      <header class="flex flex-wrap items-center justify-between gap-3 p-3">
        ${Filters(repos)}
        <input type="search" placeholder="Search repositories" autocomplete="off" spellcheck="false" ${search} />
      </header>
      <table>
        <thead>
          <tr>
            <th>Repository</th>
            <th>Last activity</th>
            <th>Build output</th>
            <th class="text-right">On disk</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          ${repos.map((repo) => Row({ repo, roots, now, actions, query }))}
        </tbody>
      </table>
    </section>
  `;
};
