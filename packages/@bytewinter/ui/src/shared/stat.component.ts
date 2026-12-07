import { html, type Subscribable } from '@grainular/nord';

type StatProps = {
  readonly label: string;
  readonly value: string | number | Subscribable<string | number>;
  readonly highlighted?: boolean;
};

/** A labelled figure on a card. */
export const Stat = ({ label, value, highlighted = false }: StatProps) => html`
  <div
    class="bg-sunken border-line data-highlighted:border-accent data-highlighted:text-accent min-w-40 flex-1 rounded-xl border px-4 py-3"
    data-highlighted="${highlighted || null}"
  >
    <div class="text-muted text-xs">${label}</div>
    <div class="mt-0.5 font-mono text-xl">${value}</div>
  </div>
`;
