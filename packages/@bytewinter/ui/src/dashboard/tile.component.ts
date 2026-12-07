import { html, on } from '@grainular/nord';
import { Icon, type IconName } from '../rail/icon.component.js';

type TileProps = {
  readonly icon: IconName;
  readonly title: string;
  readonly text: string;
  /** Names the tile, for what has to find it. */
  readonly part: string;
  readonly onClick: () => void;
};

/** A clickable card with an icon, a figure and a line about it. */
export const Tile = ({ icon, title, text, part, onClick }: TileProps) => html`
  <button type="button" class="tile" data-part="${part}" ${on('click', onClick)}>
    <span class="well">${Icon(icon, 'size-8')}</span>
    <span class="min-w-0">
      <span class="block text-base font-semibold tabular-nums">${title}</span>
      <span class="text-muted mt-1 block text-xs">${text}</span>
    </span>
  </button>
`;
