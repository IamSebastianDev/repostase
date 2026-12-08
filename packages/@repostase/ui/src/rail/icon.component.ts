import { html } from '@grainular/nord';

// Drawn on a grid of 16 with one stroke weight, so they sit together. A handful of
// paths is not worth an icon library.
const paths = {
  toggle: 'M2.5 4h11M2.5 8h11M2.5 12h11',
  overview: 'M2.5 7.5L8 3l5.5 4.5M4 6.8v6.7h8V6.8',
  all: 'M2 4.5v8h12V6H8L6.5 4.5z',
  stale: 'M8 2.5a5.5 5.5 0 1 0 0 11a5.5 5.5 0 1 0 0-11M8 5v3l2 1.5',
  active: 'M1.5 8h3L6.5 3.5l3 9L11.5 8h3',
  swept: 'M3 8a5 5 0 1 0 1.5-3.5M4.5 1.5v3h3',
  pinned: 'M5.5 2.5h5M6.5 2.5v4L4.5 9.5h7l-2-3v-4M8 9.5v4',
  history: 'M5.5 4h8M5.5 8h8M5.5 12h8M2.5 4h.5M2.5 8h.5M2.5 12h.5',
  trash: 'M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.5 8.5h6l.5-8.5',
  settings: 'M2.5 5h6M11.5 5h2M2.5 11h2M7.5 11h6M10 3.5v3M6 9.5v3',
} as const;

export type IconName = keyof typeof paths;

/** A line icon in the colour of the text around it. */
export const Icon = (name: IconName, size = 'size-4') => html`
  <svg class="${size} shrink-0" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.3">
    <path d="${paths[name]}" stroke-linecap="round" stroke-linejoin="round" />
  </svg>
`;
