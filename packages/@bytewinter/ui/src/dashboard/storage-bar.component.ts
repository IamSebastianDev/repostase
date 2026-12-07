import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import type { summarize } from './summarize.js';

type Summary = ReturnType<typeof summarize>;
type Part = { readonly key: 'sweepable' | 'inUse' | 'kept' | 'git' | 'source'; label: string; color: string };

const parts: readonly Part[] = [
  { key: 'sweepable', label: 'Stale build output', color: 'bg-accent' },
  { key: 'inUse', label: 'Active build output', color: 'bg-accent-dim' },
  { key: 'kept', label: 'Other, kept', color: 'bg-kept' },
  { key: 'git', label: 'Git history', color: 'bg-history' },
  { key: 'source', label: 'Source', color: 'bg-source' },
];

// Each segment grows with its size, so the browser works out the proportions.
/** All the disk space of the repositories, as one bar with its legend. */
export const StorageBar = (summary: Summary) => {
  const shown = parts.filter(({ key }) => summary[key] > 0);

  return html`
    <div class="flex flex-col gap-3">
      <div class="bg-raised flex h-3 gap-0.5 overflow-hidden rounded-full">
        ${shown.map(({ key, color }) => html`<div class="${color} basis-0" style="flex-grow: ${summary[key]}"></div>`)}
      </div>
      <ul class="m-0 flex list-none flex-wrap items-center gap-x-6 gap-y-2 p-0 text-xs">
        ${shown.map(
          ({ key, label, color }) =>
            html`<li class="flex items-center gap-2">
              <span class="${color} size-2 rounded-full"></span>
              <span class="text-muted">${label}</span>
              <span class="font-mono">${formatBytes(summary[key])}</span>
            </li>`,
        )}
        <li class="text-muted ml-auto">${formatBytes(summary.total)} on disk</li>
      </ul>
    </div>
  `;
};
