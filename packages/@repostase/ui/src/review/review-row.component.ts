import { html } from '@grainular/nord';
import { checkedWhen } from '../shared/checked-when.directive.js';
import { formatAge } from '../shared/format-age.js';
import { formatBytes } from '../shared/format-bytes.js';
import { locate } from '../shared/locate.js';
import { groupFolders } from './group-folders.js';
import type { PlannedRepo } from './sweep-plan.js';
import './review-row.component.css';

// As many kinds of folder as read at a glance; the rest are counted.
const named = 2;

const describeFolders = (repo: PlannedRepo) => {
  const groups = groupFolders(repo.artifacts);
  const listed = groups.slice(0, named).map(({ name, count }) => (count > 1 ? `${name} ×${count}` : name));
  const more = groups.length - listed.length;

  return [...listed, ...(more > 0 ? [`+${more} more`] : [])].join(', ');
};

type ReviewRowProps = {
  readonly repo: PlannedRepo;
  readonly roots: readonly string[];
  readonly now: number;
  /** Whether it starts out checked. */
  readonly checked: boolean;
};

/** One repository of the review: whether to sweep it, and exactly what would go. */
export const ReviewRow = ({ repo, roots, now, checked }: ReviewRowProps) => {
  const { folder, name } = locate(repo.path, roots);
  const uncommitted = repo.keptUncommittedFiles;
  const facts = [folder, formatAge(repo.lastActivity, now)].filter(Boolean).join(' · ');

  // A monorepo can hold dozens of folders, so the row sums them up by name. Every
  // single path stays one click away, in a native `details`.
  return html`
    <div class="review-row">
      <label class="repo">
        <input type="checkbox" data-repo="${repo.path}" ${checkedWhen(checked)} />
        <span class="flex min-w-0 flex-wrap items-baseline gap-x-3">
          <span class="truncate">${name}</span>
          <span class="text-muted text-xs">
            ${facts}
            ${
              uncommitted > 0
                ? html`<span class="text-warning">
                    · ${uncommitted} uncommitted ${uncommitted === 1 ? 'file' : 'files'} (kept)
                  </span>`
                : null
            }
          </span>
        </span>
      </label>
      <details>
        <summary>${describeFolders(repo)}</summary>
        <ul>
          ${repo.artifacts.map((artifact) => html`<li>${artifact.path}/ ${formatBytes(artifact.bytes)}</li>`)}
        </ul>
      </details>
      <span class="total">${formatBytes(repo.bytes)}</span>
    </div>
  `;
};
