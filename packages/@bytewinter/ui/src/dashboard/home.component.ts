import { html, on } from '@grainular/nord';
import { section } from '../rail/section.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { formatSince } from '../shared/format-since.js';
import { HistoryChart } from './history-chart.component.js';
import { LanguageList } from './language-list.component.js';
import { LargestList } from './largest-list.component.js';
import type { Overview } from './overview.js';
import { StorageBar } from './storage-bar.component.js';
import type { summarize } from './summarize.js';
import { Tile } from './tile.component.js';
import './home.component.css';

type HomeProps = {
  readonly overview: Overview;
  readonly summary: ReturnType<typeof summarize>;
  readonly now: number;
  readonly onRescan: () => void;
  readonly onReview: () => void;
  readonly onOpen: (repo: string) => void;
};

const plural = (count: number, one: string, many: string) => `${formatCount(count)} ${count === 1 ? one : many}`;

/** The start screen: what there is, what can go, and where to look next. */
export const Home = ({ overview, summary, now, onRescan, onReview, onOpen }: HomeProps) => {
  const { repos, roots, languages, staleAfterDays } = overview;
  const stale = plural(summary.stale, 'repository', 'repositories');
  const code = `${plural(summary.files, 'file', 'files')} in ${plural(languages.length, 'language', 'languages')}`;
  const tiles = [
    {
      part: 'review',
      icon: 'swept' as const,
      title: `${formatBytes(summary.sweepable)} ready to sweep`,
      text: `Build output of ${stale} untouched for ${staleAfterDays} days. Review before anything goes.`,
      onClick: onReview,
    },
    {
      part: 'in-use',
      icon: 'active' as const,
      title: `${formatBytes(summary.inUse)} in active repositories`,
      text: 'Never swept by itself. Look through them and pick what can go.',
      onClick: () => section.set(summary.inUse > 0 ? 'active' : 'all'),
    },
    {
      part: 'repositories',
      icon: 'all' as const,
      title: plural(repos.length, 'repository', 'repositories'),
      text: `${formatBytes(summary.total)} on disk. Search, sort out and open each one.`,
      onClick: () => section.set('all'),
    },
    {
      part: 'code',
      icon: 'lines' as const,
      title: `${formatCount(summary.lines)} lines of code`,
      text: `${code}. Open a repository for its own figures.`,
      onClick: () => section.set('all'),
    },
  ];

  return html`
    <div class="home">
      <header>
        <div class="min-w-0 flex-1">
          <h2>Overview</h2>
          <p class="text-muted m-0 truncate">
            <span class="font-mono">${roots.join(', ')}</span> · scanned ${formatSince(overview.scannedAt, now)}
          </p>
        </div>
        <button type="button" class="button" data-part="rescan" ${on('click', onRescan)}>Rescan</button>
      </header>

      <div class="flex flex-wrap gap-3">${tiles.map(Tile)}</div>

      <section class="card">
        <h3 class="mb-3">Disk space</h3>
        ${StorageBar(summary)}
      </section>

      <div class="flex flex-wrap gap-3">
        <div class="card min-w-0 grow basis-80">${LargestList({ repos, roots, onOpen })}</div>
        <div class="card min-w-0 grow basis-80">${LanguageList({ languages, total: summary.lines })}</div>
      </div>

      <div class="card">
        ${HistoryChart({ history: overview.history, sweeps: overview.sweeps, reclaimed: overview.reclaimedBytes })}
      </div>
    </div>
  `;
};
