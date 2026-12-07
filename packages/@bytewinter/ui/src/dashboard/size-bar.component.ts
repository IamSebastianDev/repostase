import { html } from '@grainular/nord';
import type { Sizes } from './overview.js';
import { sizeParts } from './size-parts.js';

// Each part grows with its size, so the browser works out the proportions.
/** A bar split into the four parts of the disk usage. */
export const SizeBar = (sizes: Sizes) => html`
  <div class="bg-raised flex h-full w-full gap-px overflow-hidden rounded-full">
    ${sizeParts
      .filter(({ key }) => sizes[key] > 0)
      .map(({ key, color }) => html`<div class="${color} basis-0" style="flex-grow: ${sizes[key]}"></div>`)}
  </div>
`;
