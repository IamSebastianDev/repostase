import { derived, type Grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { formatAge } from '../shared/format-age.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { locate } from '../shared/locate.js';
import type { OverviewRepo } from './overview.js';
import { RowAction } from './row-action.component.js';
import type { RowActions } from './row-actions.js';
import { stateNames } from './state-names.js';
import { sortable } from './sortable.directive.js';
import { totalOf } from './summarize.js';
import './repo-table.component.css';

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
  const missing = derived(query, (text) => !repo.path.toLowerCase().includes(text) || null);

  return html`
    <tr data-repo="${repo.path}" data-state="${repo.state}" data-hidden="${missing}">
      <td class="name" data-value="${name}">
        <button type="button" data-part="open" ${on('click', () => actions.onOpen(repo.path))}>
          ${name} <span class="text-muted text-xs">${folder}</span>
        </button>
      </td>
      <td class="state" data-value="${stateNames[repo.state]}">${stateNames[repo.state]}</td>
      <td class="text-muted" data-value="${repo.ecosystems.join(', ')}">${repo.ecosystems.join(', ')}</td>
      <td class="number text-muted" data-value="${repo.lines}">${formatCount(repo.lines)}</td>
      <td class="text-muted" data-value="${repo.lastActivity ?? 0}">${formatAge(repo.lastActivity, now)}</td>
      <td class="number output" data-value="${regenerable}" data-empty="${regenerable === 0 || null}">
        ${formatBytes(regenerable)}
      </td>
      <td class="number text-muted" data-value="${totalOf(repo.sizes)}">${formatBytes(totalOf(repo.sizes))}</td>
      <td>${RowAction({ repo, actions })}</td>
    </tr>
  `;
};

type RepoTableProps = Omit<RowProps, 'repo'> & { readonly repos: readonly OverviewRepo[] };

// Last activity sorts like a number: it is a point in time.
const columns = [
  { label: 'Name', order: 'text' },
  { label: 'State', order: 'text' },
  { label: 'Type', order: 'text' },
  { label: 'Lines', order: 'number', align: 'number' },
  { label: 'Last activity', order: 'number' },
  { label: 'Build output', order: 'number', align: 'number' },
  { label: 'Size', order: 'number', align: 'number' },
];

/** Every repository with its figures, sortable by each of them. */
export const RepoTable = ({ repos, ...row }: RepoTableProps) => html`
  <table class="repo-table" ${sortable}>
    <thead>
      <tr>
        ${columns.map(
          ({ label, order, align }) =>
            html`<th class="${align ?? ''}">
              <button type="button" data-order="${order}">${label}</button>
            </th>`,
        )}
        <th></th>
      </tr>
    </thead>
    <tbody>
      ${repos.map((repo) => Row({ repo, ...row }))}
    </tbody>
  </table>
`;
