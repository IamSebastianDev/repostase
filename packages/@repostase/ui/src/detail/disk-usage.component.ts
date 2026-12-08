import { html } from '@grainular/nord';
import type { OverviewRepo, Sizes } from '../dashboard/overview.js';
import { totalOf } from '../dashboard/summarize.js';
import { formatBytes } from '../shared/format-bytes.js';
import type { DetailArtifact } from './repo-detail.js';

const parts: readonly { readonly key: keyof Sizes; readonly label: string; readonly color: string }[] = [
  { key: 'regenerable', label: 'Build output', color: 'bg-series-1' },
  { key: 'other', label: 'Other ignored', color: 'bg-series-3' },
  { key: 'git', label: 'Git', color: 'bg-series-4' },
  { key: 'source', label: 'Source', color: 'bg-series-5' },
];

/** Where a repository's disk space goes, down to each build output folder. */
export const DiskUsage = ({ sizes }: OverviewRepo, artifacts: readonly DetailArtifact[]) => html`
  <section class="flex flex-col gap-2">
    <h3>Disk · ${formatBytes(totalOf(sizes))}</h3>
    <div class="flex h-1.5 gap-px overflow-hidden rounded-full">
      ${parts
        .filter(({ key }) => sizes[key] > 0)
        .map(({ key, color }) => html`<div class="${color} basis-0" style="flex-grow: ${sizes[key]}"></div>`)}
    </div>
    <ul class="m-0 list-none p-0">
      ${parts.map(
        ({ key, label, color }) =>
          html`<li class="flex items-center gap-2 py-0.5">
            <span class="${color} size-2 rounded-sm"></span>
            <span class="text-muted flex-1">${label}</span>
            <span class="tabular-nums">${formatBytes(sizes[key])}</span>
          </li>`,
      )}
    </ul>
  </section>
  <section class="flex flex-col gap-2">
    <h3>Build output folders</h3>
    ${artifacts.length === 0 ? html`<p class="text-muted m-0">None.</p>` : null}
    <ul class="m-0 list-none p-0">
      ${artifacts.map(
        ({ path, ecosystem, bytes }) =>
          html`<li class="flex items-baseline gap-3 py-0.5">
            <span class="min-w-0 flex-1 truncate font-mono text-xs" title="${path}">${path}</span>
            <span class="text-muted text-xs">${ecosystem}</span>
            <span class="w-16 shrink-0 text-right tabular-nums">${formatBytes(bytes)}</span>
          </li>`,
      )}
    </ul>
  </section>
`;
