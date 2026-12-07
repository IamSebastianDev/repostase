import { html, on } from '@grainular/nord';
import { formatAge } from '../shared/format-age.js';
import { formatBytes } from '../shared/format-bytes.js';
import { groupFolders } from './group-folders.js';
import type { PlannedRepo } from './sweep-plan.js';
import './review-row.component.css';

type ReviewRowProps = {
  readonly repo: PlannedRepo;
  readonly now: number;
  readonly onToggle: (chosen: boolean) => void;
};

/** One repository of the review: whether to sweep it, and exactly what would go. */
export const ReviewRow = ({ repo, now, onToggle }: ReviewRowProps) => {
  const cut = repo.path.lastIndexOf('/');
  const [folder, name] = [repo.path.slice(0, cut), repo.path.slice(cut + 1)];
  const toggle = on('change', ({ target }) => onToggle((target as HTMLInputElement).checked));
  const uncommitted = repo.keptUncommittedFiles;

  // A monorepo can hold dozens of folders, so the row sums them up by name. Every
  // single path stays one click away, in a native `details`.
  return html`
    <div class="review-row">
      <label class="repo">
        <input type="checkbox" checked data-repo="${repo.path}" ${toggle} />
        <span class="min-w-0">
          <span class="block truncate text-sm font-medium">${name}</span>
          <span class="text-muted block font-mono text-xs">
            ${folder} · ${formatAge(repo.lastActivity, now)}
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
        <summary>
          ${groupFolders(repo.artifacts).map(
            (group) =>
              html`<span class="chip">
                ${group.name}/ ${group.count > 1 ? `×${group.count} ` : ''}${formatBytes(group.bytes)}
              </span>`,
          )}
        </summary>
        <ul>
          ${repo.artifacts.map((artifact) => html`<li>${artifact.path}/ ${formatBytes(artifact.bytes)}</li>`)}
        </ul>
      </details>
      <span class="total">${formatBytes(repo.bytes)}</span>
    </div>
  `;
};
