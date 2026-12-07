import { html, on } from '@grainular/nord';
import type { OverviewRepo, RepoState } from './overview.js';
import type { RowActions } from './row-actions.js';

// Active and pinned repositories are left alone, so they offer nothing.
const offers: Partial<Record<RepoState, { readonly label: string; readonly run: keyof RowActions }>> = {
  stale: { label: 'Sweep', run: 'onSweep' },
  swept: { label: 'Restore', run: 'onRestore' },
};

/** The button a repository's state allows for, if any. */
export const RowAction = ({ repo, actions }: { repo: OverviewRepo; actions: RowActions }) => {
  const offer = offers[repo.state];
  const nothingToSweep = repo.state === 'stale' && repo.sizes.regenerable === 0;
  if (!offer || nothingToSweep) return null;

  return html`
    <button
      type="button"
      class="row-action"
      data-state="${repo.state}"
      ${on('click', () => actions[offer.run](repo.path))}
    >
      ${offer.label}
    </button>
  `;
};
