import { html, on } from '@grainular/nord';
import type { OverviewRepo, RepoState } from './overview.js';
import type { RowActions } from './row-actions.js';

// Active and pinned repositories are left alone, so they offer nothing.
const offers: Partial<Record<RepoState, { readonly label: string; readonly run: 'onSweep' | 'onRestore' }>> = {
  stale: { label: 'Sweep', run: 'onSweep' },
  swept: { label: 'Restore', run: 'onRestore' },
};

type RowActionProps = { readonly repo: OverviewRepo; readonly actions: RowActions };

/** The button a repository's state allows for, if any. */
const StateAction = ({ repo, actions }: RowActionProps) => {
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

/** What can be done with a repository: what its state allows, and pinning. */
export const RowAction = ({ repo, actions }: RowActionProps) => {
  const pinned = repo.state === 'pinned';

  return html`
    <div class="flex items-center justify-end gap-2">
      ${StateAction({ repo, actions })}
      <button type="button" class="pin" ${on('click', () => actions.onPin(repo.path, !pinned))}>
        ${pinned ? 'Unpin' : 'Pin'}
      </button>
    </div>
  `;
};
