import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { locate } from '../shared/locate.js';
import type { OverviewRepo } from './overview.js';
import { stateNames } from './state-names.js';

// Enough to show where the space is without becoming the list itself.
const shown = 6;

type LargestListProps = {
  readonly repos: readonly OverviewRepo[];
  readonly roots: readonly string[];
  readonly onOpen: (repo: string) => void;
};

/** The repositories with the most build output, each leading to its details. */
export const LargestList = ({ repos, roots, onOpen }: LargestListProps) => html`
  <section class="flex flex-col gap-2">
    <h3>Largest build output</h3>
    <ul class="m-0 list-none p-0">
      ${repos
        .filter((repo) => repo.sizes.regenerable > 0)
        .slice(0, shown)
        .map(
          (repo) =>
            html`<li>
              <button type="button" class="largest" data-largest="${repo.path}" ${on('click', () => onOpen(repo.path))}>
                <span class="min-w-0 flex-1 truncate">${locate(repo.path, roots).name}</span>
                <span class="text-muted text-xs">${stateNames[repo.state]}</span>
                <span class="w-20 text-right tabular-nums">${formatBytes(repo.sizes.regenerable)}</span>
              </button>
            </li>`,
        )}
    </ul>
  </section>
`;
