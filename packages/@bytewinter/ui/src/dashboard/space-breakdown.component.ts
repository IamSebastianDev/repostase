import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import type { Sizes } from './overview.js';
import { SizeBar } from './size-bar.component.js';
import { sizeParts } from './size-parts.js';

/** Where the space goes, across all repositories. */
export const SpaceBreakdown = (sizes: Sizes) => html`
  <section class="dashboard-card flex min-w-80 flex-1 flex-col gap-3.5">
    <h3>Where the space goes</h3>
    <div class="h-3.5">${SizeBar(sizes)}</div>
    <ul class="m-0 flex list-none flex-col gap-1.5 p-0 text-sm">
      ${sizeParts.map(
        ({ key, label, color }) =>
          html`<li class="flex items-center gap-2">
            <span class="${color} size-2 rounded-full"></span>
            <span class="text-muted flex-1">${label}</span>
            <span class="font-mono">${formatBytes(sizes[key])}</span>
          </li>`,
      )}
    </ul>
  </section>
`;
