import { html, on } from '@grainular/nord';
import { ring } from './ring.directive.js';
import type { Slice } from './slice.js';
import './radial-chart.component.css';

type RadialChartProps = {
  readonly title: string;
  /** Names the chart, for what has to find it. */
  readonly part: string;
  /** What the middle of the ring says while nothing is pointed at. */
  readonly total: { readonly value: string; readonly label: string };
  readonly slices: readonly Slice[];
};

const Entry = ({ slot, label, display, onClick }: Slice) => {
  const content = html`<span class="swatch"></span><span class="name">${label}</span>
    <span class="value">${display}</span>`;
  if (!onClick) return html`<li data-slot="${slot}">${content}</li>`;

  return html`<li data-slot="${slot}">
    <button type="button" data-entry="${label}" ${on('click', onClick)}>${content}</button>
  </li>`;
};

// Pointing at a segment or its legend entry puts its figure in the middle. Every
// figure is there from the start and CSS picks the one to show.
const Figure = ({ slot, label, value }: { slot: string | number; label: string; value: string }) => html`
  <span class="figure" data-for="${slot}">
    <strong>${value}</strong>
    <small>${label}</small>
  </span>
`;

/** A whole as a segmented ring, with a legend giving every figure. */
export const RadialChart = ({ title, part, total, slices }: RadialChartProps) => html`
  <section class="radial-chart" data-part="${part}">
    <h3>${title}</h3>
    <div class="body">
      <div class="dial">
        <svg viewBox="0 0 100 100" ${ring(slices)}></svg>
        ${Figure({ slot: 'total', ...total })}
        ${slices.map(({ slot, label, display }) => Figure({ slot, label, value: display }))}
      </div>
      <ul>
        ${slices.map(Entry)}
      </ul>
    </div>
  </section>
`;
