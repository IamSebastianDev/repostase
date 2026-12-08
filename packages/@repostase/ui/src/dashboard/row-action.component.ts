import { html, on } from '@grainular/nord';
import { Icon } from '../rail/icon.component.js';
import type { OverviewRepo, RepoState } from './overview.js';
import type { RowActions } from './row-actions.js';

// An active repository is never swept by itself, but may be picked. Sweeping always
// leads to the review first. Pinned ones offer nothing.
const offers: Partial<Record<RepoState, { readonly label: string; readonly run: 'onSweep' | 'onRestore' }>> = {
  stale: { label: 'Sweep', run: 'onSweep' },
  active: { label: 'Sweep…', run: 'onSweep' },
  swept: { label: 'Restore', run: 'onRestore' },
};

type RowActionProps = { readonly repo: OverviewRepo; readonly actions: RowActions };

/** The button a repository's state allows for, if any. */
const StateAction = ({ repo, actions }: RowActionProps) => {
  const offer = offers[repo.state];
  const nothingToSweep = offer?.run === 'onSweep' && repo.sizes.regenerable === 0;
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

// Pinned repositories are never touched, so they get no way to delete them. The
// button keeps its place so the others line up.
const Delete = ({ repo, actions }: RowActionProps) => html`
  <button
    type="button"
    class="delete"
    data-part="delete"
    title="Delete repository…"
    disabled="${repo.state === 'pinned'}"
    ${on('click', () => actions.onDelete(repo.path))}
  >
    ${Icon('trash')}
  </button>
`;

/** What can be done with a repository: what its state allows, pinning and deleting. */
export const RowAction = ({ repo, actions }: RowActionProps) => {
  const pinned = repo.state === 'pinned';

  return html`
    <div class="flex items-center justify-end gap-2">
      ${StateAction({ repo, actions })}
      <button type="button" class="pin" ${on('click', () => actions.onPin(repo.path, !pinned))}>
        ${pinned ? 'Unpin' : 'Pin'}
      </button>
      ${Delete({ repo, actions })}
    </div>
  `;
};
