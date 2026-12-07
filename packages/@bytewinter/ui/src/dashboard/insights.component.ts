import { html } from '@grainular/nord';
import { formatCount } from '../shared/format-count.js';
import { HistoryChart } from './history-chart.component.js';
import { LanguageList } from './language-list.component.js';
import type { Overview } from './overview.js';
import type { summarize } from './summarize.js';

type InsightsProps = { readonly overview: Overview; readonly summary: ReturnType<typeof summarize> };

// Nothing here calls for action, which is why it is a view of its own rather than
// standing between the user and the repositories.
/** The figures worth knowing: history, code and languages. */
export const Insights = ({ overview, summary }: InsightsProps) => {
  const figures = [
    { label: 'Repositories', value: formatCount(overview.repos.length) },
    { label: 'Code files', value: formatCount(summary.files) },
    { label: 'Lines of code', value: formatCount(summary.lines) },
    { label: 'Languages', value: formatCount(overview.languages.length) },
  ];

  return html`
    <div class="insights flex flex-col">
      <dl class="border-line m-0 flex flex-wrap gap-4 border-b p-4">
        ${figures.map(
          ({ label, value }) =>
            html`<div class="min-w-28 flex-1">
              <dt class="text-muted text-xs">${label}</dt>
              <dd class="m-0 text-xl tabular-nums">${value}</dd>
            </div>`,
        )}
      </dl>
      <div class="flex flex-wrap gap-6 p-4">
        ${HistoryChart({ history: overview.history, sweeps: overview.sweeps, reclaimed: overview.reclaimedBytes })}
        <div class="min-w-0 grow basis-64">
          ${LanguageList({ languages: overview.languages, total: summary.lines })}
        </div>
      </div>
    </div>
  `;
};
