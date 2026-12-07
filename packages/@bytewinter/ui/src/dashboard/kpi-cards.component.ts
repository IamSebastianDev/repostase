import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import type { Overview } from './overview.js';
import type { summarize } from './summarize.js';

type KpiCardsProps = { readonly overview: Overview; readonly summary: ReturnType<typeof summarize> };

/** The headline figures. */
export const KpiCards = ({ overview, summary }: KpiCardsProps) => {
  const { repos, languages, staleAfterDays } = overview;
  const share = Math.round((summary.sizes.regenerable / Math.max(summary.total, 1)) * 100);
  const cards = [
    { label: 'Repositories', value: repos.length, note: `${summary.stale} stale (over ${staleAfterDays} days)` },
    {
      label: 'Total on disk',
      value: formatBytes(summary.total),
      note: `of which .git: ${formatBytes(summary.sizes.git)}`,
    },
    { label: 'Reclaimable', value: formatBytes(summary.sizes.regenerable), note: `${share}% of total`, accent: true },
    { label: 'Files', value: formatCount(summary.files), note: 'counted as code' },
    {
      label: 'Lines of code',
      value: formatCount(summary.lines),
      note: `${languages.length} ${languages.length === 1 ? 'language' : 'languages'}`,
    },
  ];

  return html`
    <div class="flex flex-wrap gap-4">
      ${cards.map(
        ({ label, value, note, accent }) =>
          html`<div class="dashboard-card min-w-44 flex-1" data-accent="${accent || null}">
            <div class="text-muted text-xs">${label}</div>
            <div class="card-value mt-1.5 font-mono text-2xl font-medium">${value}</div>
            <div class="text-muted mt-1 text-xs">${note}</div>
          </div>`,
      )}
    </div>
  `;
};
