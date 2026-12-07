import { derived } from '@grainular/grains';
import type { Grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { Panel } from '../shared/panel.component.js';
import type { JobProgress } from './job-progress.js';
import '../shared/button.css';
import './job-status.component.css';

type JobStatusProps = {
  readonly title: string;
  /** `null` until the first repository is done. */
  readonly progress: Grain<JobProgress | null>;
  readonly stopLabel: string;
  readonly onStop: () => void;
};

/** A running job with its progress and a way to stop it. */
export const JobStatus = ({ title, progress, stopLabel, onStop }: JobStatusProps) =>
  Panel({
    children: html`
      <header class="flex flex-wrap items-baseline justify-between gap-3">
        <h2 class="m-0 text-base font-semibold">${title}</h2>
        <span class="text-muted font-mono text-xs">
          ${derived(progress, (current) => (current ? `${current.done} of ${current.total}` : ''))}
        </span>
      </header>
      <progress
        class="job-progress"
        max="${derived(progress, (current) => current?.total ?? 1)}"
        value="${derived(progress, (current) => current?.done ?? 0)}"
      ></progress>
      <p class="text-muted m-0 truncate font-mono text-xs">
        ${derived(progress, (current) => current?.path ?? 'Looking for repositories…')}
      </p>
      <button type="button" class="button justify-self-end" ${on('click', onStop)}>${stopLabel}</button>
    `,
  });
