import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import type { summarize } from './summarize.js';

type Summary = ReturnType<typeof summarize>;
type Part = { readonly key: 'sweepable' | 'inUse' | 'kept' | 'git' | 'source'; label: string; color: string };

const parts: readonly Part[] = [
  { key: 'sweepable', label: 'Stale output', color: 'bg-accent' },
  { key: 'inUse', label: 'Active output', color: 'bg-accent-dim' },
  { key: 'kept', label: 'Other, kept', color: 'bg-kept' },
  { key: 'git', label: 'Git', color: 'bg-history' },
  { key: 'source', label: 'Source', color: 'bg-source' },
];

// Each segment grows with its size, so the browser works out the proportions.
/** The status bar: all the disk space of the repositories, as one bar with its legend. */
export const StorageBar = (summary: Summary) => {
  const shown = parts.filter(({ key }) => summary[key] > 0);

  return html`
    <footer class="bg-chrome border-sunken flex flex-col gap-1.5 border-t px-3 py-2">
      <div class="flex h-1.5 gap-px overflow-hidden rounded-full">
        ${shown.map(({ key, color }) => html`<div class="${color} basis-0" style="flex-grow: ${summary[key]}"></div>`)}
      </div>
      <ul class="m-0 flex list-none flex-wrap items-center gap-x-4 p-0 text-xs tabular-nums">
        ${shown.map(
          ({ key, label, color }) =>
            html`<li class="flex items-center gap-1.5">
              <span class="${color} size-2 rounded-sm"></span>
              <span class="text-muted">${label}</span>
              <span>${formatBytes(summary[key])}</span>
            </li>`,
        )}
        <li class="text-muted ml-auto">${formatBytes(summary.total)} on disk</li>
      </ul>
    </footer>
  `;
};
