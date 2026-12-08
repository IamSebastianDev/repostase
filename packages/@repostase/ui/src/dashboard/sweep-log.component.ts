import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { locate } from '../shared/locate.js';
import type { SweepTotal } from './overview.js';
import './sweep-log.component.css';

const date = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'short' });
const counted = (count: number, one: string, many: string) => `${count} ${count === 1 ? one : many}`;

type SweepLogProps = {
  readonly sweeps: readonly SweepTotal[];
  readonly roots: readonly string[];
};

// An empty path stands for a repository that was deleted as a whole.
const summary = (folders: SweepTotal['folders']) => {
  const repos = counted(new Set(folders.map((folder) => folder.repo)).size, 'repository', 'repositories');
  if (folders.every((folder) => folder.path === '')) return `Deleted ${repos}`;

  return `${counted(folders.length, 'folder', 'folders')} in ${repos}`;
};

const Sweep = ({ sweptAt, bytes, folders }: SweepTotal, roots: readonly string[]) => {
  return html`
    <details>
      <summary>
        <span class="flex-1">${date.format(sweptAt * 1000)}</span>
        <span class="text-muted">${summary(folders)}</span>
        <span class="w-20 text-right tabular-nums">${formatBytes(bytes)}</span>
      </summary>
      <ul>
        ${folders.map(
          (folder) =>
            html`<li>
              <span class="shrink-0">${locate(folder.repo, roots).name}</span>
              <span class="text-muted min-w-0 flex-1 truncate font-mono text-xs">
                ${folder.path ? `${folder.path}/` : 'whole repository'}
              </span>
              <span class="w-20 text-right tabular-nums">${formatBytes(folder.bytes)}</span>
            </li>`,
        )}
      </ul>
    </details>
  `;
};

/** Every sweep so far, newest first, each opening onto what it removed. */
export const SweepLog = ({ sweeps, roots }: SweepLogProps) => html`
  <div class="sweep-log">
    ${sweeps.length === 0 ? html`<p class="text-muted m-0 text-sm">No sweeps yet.</p>` : null}
    ${sweeps.toReversed().map((sweep) => Sweep(sweep, roots))}
  </div>
`;
