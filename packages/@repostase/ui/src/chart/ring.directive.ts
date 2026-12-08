import { createDirective } from '@grainular/nord';
import type { Slice } from './slice.js';

// A circle of this circumference makes every length on it a percentage.
const around = 100;
const gap = 0.7;
// A sliver still has to be seen.
const smallest = 1.2;

const circle = () => document.createElementNS('http://www.w3.org/2000/svg', 'circle');

const arc = ({ slot, label, display }: Slice, length: number, start: number) => {
  const segment = circle();
  const title = document.createElementNS('http://www.w3.org/2000/svg', 'title');
  title.textContent = `${label}: ${display}`;

  const attributes = { cx: 50, cy: 50, r: 42, pathLength: around, 'data-slot': slot };
  for (const [name, value] of Object.entries(attributes)) segment.setAttribute(name, String(value));
  segment.setAttribute('stroke-dasharray', `${Math.max(length - gap, 0)} ${around}`);
  segment.setAttribute('stroke-dashoffset', String(-start));
  segment.append(title);

  return segment;
};

// The template parser would create these as HTML elements, which draw nothing.
/** Draws the slices as a segmented ring into an `svg`. */
export const ring = (slices: readonly Slice[]) =>
  createDirective<Element>((svg) => {
    const total = slices.reduce((sum, { value }) => sum + value, 0);
    const lengths = slices.map(({ value }) => Math.max((value / total) * around, smallest));
    const scale = around / lengths.reduce((sum, length) => sum + length, 0);

    let start = 0;
    for (const [index, slice] of slices.entries()) {
      const length = lengths[index]! * scale;
      svg.append(arc(slice, length, start));
      start += length;
    }
  });
