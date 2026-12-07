import { html, on } from '@grainular/nord';
import type { Overview, OverviewRepo } from '../dashboard/overview.js';
import { summarize } from '../dashboard/summarize.js';
import { formatBytes } from '../shared/format-bytes.js';
import { locate } from '../shared/locate.js';
import { scheduleLine, type Schedule } from './schedule-line.js';
import { SweepNowButton } from './sweep-now-button.component.js';
import './tray-popover.component.css';

type TrayPopoverProps = {
  /** `null` before the first scan. */
  readonly overview: Overview | null;
  readonly now: number;
  readonly schedule: Schedule | null;
  /** What is going on, or what went wrong. */
  readonly status: string | null;
  readonly busy: boolean;
  readonly onSweepNow: () => void;
  readonly onReview: () => void;
  readonly onOpen: () => void;
  readonly onSettings: () => void;
  readonly onTogglePause: () => void;
  readonly onQuit: () => void;
};

// As many as fit without scrolling.
const shown = 4;

const Largest = (repo: OverviewRepo, roots: readonly string[], now: number) => {
  const days = Math.floor(Math.max(now - (repo.lastActivity ?? now), 0) / (24 * 60 * 60));

  return html`
    <li class="largest">
      <span class="min-w-0">
        <span class="block truncate text-sm font-medium">${locate(repo.path, roots).name}</span>
        <span class="text-muted block truncate text-xs">${days} days · ${repo.ecosystems.join(', ')}</span>
      </span>
      <span class="text-accent shrink-0 font-mono text-sm">${formatBytes(repo.sizes.regenerable)}</span>
    </li>
  `;
};

const Figures = (props: TrayPopoverProps & { readonly overview: Overview }) => {
  const { overview, now, schedule, busy, onSweepNow, onReview } = props;
  const summary = summarize(overview);
  const amount = formatBytes(summary.sweepable);
  const candidates = overview.repos.filter((repo) => repo.state === 'stale' && repo.sizes.regenerable > 0);
  const totals = [
    { label: 'Repos', value: overview.repos.length },
    { label: 'On disk', value: formatBytes(summary.total) },
    { label: 'Reclaimed', value: formatBytes(overview.reclaimedBytes) },
  ];

  return html`
    <div class="px-5 pt-2">
      <div class="text-muted text-xs">Reclaimable</div>
      <div class="text-accent mt-1 font-mono text-4xl font-medium" data-part="amount">${amount}</div>
      <div class="text-muted mt-1.5 text-sm">
        across ${summary.stale} stale ${summary.stale === 1 ? 'repository' : 'repositories'}
      </div>
      ${
        summary.inUse > 0
          ? html`<div class="text-muted text-xs" data-part="in-use">
              ${formatBytes(summary.inUse)} more in active ones, yours to pick in Review
            </div>`
          : null
      }
      <div class="mt-4 flex gap-2.5">
        ${SweepNowButton({ amount, disabled: busy || candidates.length === 0, onConfirm: onSweepNow })}
        <button type="button" class="button flex-1" data-part="review" disabled="${busy}" ${on('click', onReview)}>
          Review…
        </button>
      </div>
      <div class="text-muted mt-3 text-xs" data-part="schedule">${schedule ? scheduleLine(schedule, now) : ''}</div>
    </div>

    <dl class="border-line mx-5 mt-4 mb-0 flex border-y py-3.5">
      ${totals.map(
        ({ label, value }) =>
          html`<div class="flex-1">
            <dt class="text-muted text-xs">${label}</dt>
            <dd class="m-0 mt-0.5 font-mono text-base">${value}</dd>
          </div>`,
      )}
    </dl>

    <div class="px-5 pt-3.5">
      <div class="text-muted text-xs">Largest reclaimable</div>
      <ul class="m-0 list-none p-0">
        ${candidates.slice(0, shown).map((repo) => Largest(repo, overview.roots, now))}
      </ul>
    </div>
  `;
};

/** The menu bar popover: what can be reclaimed, at a glance. */
export const TrayPopover = (props: TrayPopoverProps) => {
  const { overview, schedule, status, onOpen, onSettings, onTogglePause, onQuit } = props;

  return html`
    <div class="tray-popover">
      <header class="flex items-center justify-between px-5 pt-2">
        <h1 class="m-0 text-base font-semibold">Bytewinter</h1>
        <button type="button" class="link text-muted" data-part="settings" ${on('click', onSettings)}>Settings</button>
      </header>
      <div class="min-h-0 flex-1 overflow-hidden">
        ${
          overview
            ? Figures({ ...props, overview })
            : html`<p class="text-muted px-5 text-sm">Nothing scanned yet. Open the dashboard to begin.</p>`
        }
      </div>
      <p class="text-muted m-0 px-5 py-2 text-xs">${status ?? ''}</p>
      <footer class="border-line flex items-center justify-between border-t px-5">
        <button type="button" class="link" data-part="open" ${on('click', onOpen)}>Open dashboard</button>
        <span class="flex gap-4">
          <button type="button" class="link text-muted" data-part="pause" ${on('click', onTogglePause)}>
            ${schedule?.settings.paused ? 'Resume schedule' : 'Pause schedule'}
          </button>
          <button type="button" class="link text-muted" ${on('click', onQuit)}>Quit</button>
        </span>
      </footer>
    </div>
  `;
};
