import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { StorageBar } from './storage-bar.component.js';
import type { summarize } from './summarize.js';
import '../shared/button.css';

type SweepHeroProps = {
  readonly summary: ReturnType<typeof summarize>;
  readonly staleAfterDays: number;
  readonly onReview: () => void;
};

// One figure and one action: what can go without a second thought, and the way
// there. The bar below puts it in proportion.
/** What is ready to sweep, and the way to do it. */
export const SweepHero = ({ summary, staleAfterDays, onReview }: SweepHeroProps) => {
  const noun = summary.stale === 1 ? 'repository' : 'repositories';

  return html`
    <section class="dashboard-card flex flex-col gap-6">
      <div class="flex flex-wrap items-center justify-between gap-6">
        <div>
          <div class="text-muted text-sm">Ready to sweep</div>
          <div class="text-accent mt-1 font-mono text-5xl font-medium tracking-tight" data-part="sweepable">
            ${formatBytes(summary.sweepable)}
          </div>
          <div class="text-muted mt-2 text-sm">
            Build output of ${summary.stale} ${noun} untouched for ${staleAfterDays} days or more
          </div>
        </div>
        <button type="button" class="button" data-variant="primary" data-part="review" ${on('click', onReview)}>
          Review sweep…
        </button>
      </div>
      ${StorageBar(summary)}
    </section>
  `;
};
