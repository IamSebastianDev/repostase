import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { Panel } from '../shared/panel.component.js';
import { describeLoss } from './describe-loss.js';
import type { Loss, RemovalPreview } from './removal-preview.js';
import '../shared/button.css';

type DeleteReviewProps = {
  readonly preview: RemovalPreview;
  readonly onCancel: () => void;
  readonly onConfirm: () => void;
};

// `required` makes the browser hold the form back until the box is checked, so
// work that exists nowhere else takes a second, deliberate step.
const Losses = (losses: readonly Loss[]) => {
  if (losses.length === 0) {
    return html`<p class="text-muted m-0">No uncommitted files, stashes or unpushed commits.</p>`;
  }

  return html`
    <div>
      <div class="font-medium">Will be lost for good</div>
      <ul class="text-warning mt-1 mb-0 max-h-48 overflow-auto pl-4 break-all" data-part="losses">
        ${losses.map((loss) => html`<li>${describeLoss(loss)}</li>`)}
      </ul>
    </div>
    <label class="flex items-center gap-2">
      <input type="checkbox" class="accent-primary m-0" data-part="understood" required />
      Delete these too
    </label>
  `;
};

/** Asks before a whole repository is deleted, saying what would be lost. */
export const DeleteReview = ({ preview, onCancel, onConfirm }: DeleteReviewProps) => {
  const { path, bytes, losses, blocked } = preview;
  const submit = on('submit', (event) => {
    event.preventDefault();
    onConfirm();
  });
  const confirm = html`<button type="submit" class="button" data-variant="danger" data-part="confirm">
    Delete repository
  </button>`;

  return Panel({
    children: html`
      <form class="grid grid-cols-1 gap-3" ${submit}>
        <h2 class="m-0 text-base font-semibold">Delete ${path.split('/').at(-1)}?</h2>
        <div class="text-muted font-mono text-xs break-all">${path} · ${formatBytes(bytes)}</div>
        <p class="m-0">The whole folder is deleted permanently, not moved to the Trash.</p>
        ${blocked ? html`<p class="text-warning m-0" data-part="blocked">${blocked}</p>` : Losses(losses)}
        <div class="flex justify-end gap-2">
          <button type="button" class="button" data-part="cancel" ${on('click', onCancel)}>Cancel</button>
          ${blocked ? null : confirm}
        </div>
      </form>
    `,
  });
};
