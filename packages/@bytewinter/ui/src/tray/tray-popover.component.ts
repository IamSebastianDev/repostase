import { html, on } from '@grainular/nord';
import type { Overview } from '../dashboard/overview.js';
import { summarize } from '../dashboard/summarize.js';
import { formatBytes } from '../shared/format-bytes.js';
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
};

const Figures = (props: TrayPopoverProps & { readonly overview: Overview }) => {
  const { overview, now, schedule, busy, onSweepNow, onReview } = props;
  const summary = summarize(overview);
  const amount = formatBytes(summary.sweepable);
  const candidates = overview.repos.filter((repo) => repo.state === 'stale' && repo.sizes.regenerable > 0);

  return html`
    <div class="px-4 pt-2">
      <div class="text-muted text-xs">Reclaimable</div>
      <div class="text-accent text-3xl font-semibold tabular-nums" data-part="amount">${amount}</div>
      <div class="text-muted">in ${summary.stale} stale ${summary.stale === 1 ? 'repository' : 'repositories'}</div>
      ${
        summary.inUse > 0
          ? html`<div class="text-muted text-xs" data-part="in-use">
              ${formatBytes(summary.inUse)} more in active repositories
            </div>`
          : null
      }
      <div class="mt-3 flex gap-2">
        ${SweepNowButton({ amount, disabled: busy || candidates.length === 0, onConfirm: onSweepNow })}
        <button type="button" class="button flex-1" data-part="review" disabled="${busy}" ${on('click', onReview)}>
          Review…
        </button>
      </div>
      <div class="text-muted mt-2 text-xs" data-part="schedule">${schedule ? scheduleLine(schedule, now) : ''}</div>
    </div>
  `;
};

// Opening and quitting are also in the menu of the icon itself, and the schedule
// is paused in the settings.
/** The menu bar popover: what can be reclaimed, at a glance. */
export const TrayPopover = (props: TrayPopoverProps) => {
  const { overview, status, onOpen, onSettings } = props;

  return html`
    <div class="tray-popover">
      <header class="flex items-center py-2 pr-2 pl-4">
        <h1 class="m-0 flex-1 text-sm font-semibold">Bytewinter</h1>
        <button type="button" class="link" data-part="open" ${on('click', onOpen)}>Dashboard</button>
        <button type="button" class="link" data-part="settings" ${on('click', onSettings)}>Settings</button>
      </header>
      ${overview ? Figures({ ...props, overview }) : html`<p class="text-muted m-0 px-4">No scan yet.</p>`}
      <p class="text-muted m-0 px-4 py-2 text-xs">${status ?? ''}</p>
    </div>
  `;
};
