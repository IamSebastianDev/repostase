import { html, on } from '@grainular/nord';
import { section } from '../rail/section.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { formatSince } from '../shared/format-since.js';
import { AccessNotice } from './access-notice.component.js';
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
  readonly onGrantAccess: () => void;
};

const plural = (count: number, one: string, many: string) => `${formatCount(count)} ${count === 1 ? one : many}`;

/** The start screen with the totals over all repositories. */
export const Home = (props: HomeProps) => {
  const { overview, summary, now, onRescan, onReview, onOpen, onGrantAccess } = props;
  const { repos, roots, languages, staleAfterDays } = overview;
  const stale = plural(summary.stale, 'repository', 'repositories');
  const code = `${plural(summary.files, 'file', 'files')} in ${plural(languages.length, 'language', 'languages')}`;
  const tiles = [
    {
      part: 'review',
      icon: 'swept' as const,
      title: `${formatBytes(summary.sweepable)} reclaimable`,
      text: `Build output in ${stale} idle for ${staleAfterDays}+ days.`,
      onClick: onReview,
    },
    {
      part: 'in-use',
      icon: 'active' as const,
      title: `${formatBytes(summary.inUse)} in active repositories`,
      text: 'Not swept automatically.',
      onClick: () => section.set(summary.inUse > 0 ? 'active' : 'all'),
    },
    {
      part: 'repositories',
      icon: 'all' as const,
      title: plural(repos.length, 'repository', 'repositories'),
      text: `${formatBytes(summary.total)} on disk.`,
      onClick: () => section.set('all'),
    },
    {
      part: 'code',
      icon: 'lines' as const,
      title: `${formatCount(summary.lines)} lines of code`,
      text: `${code}.`,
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

      ${overview.unreadable.length > 0 ? AccessNotice({ folders: overview.unreadable, onGrant: onGrantAccess }) : null}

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
