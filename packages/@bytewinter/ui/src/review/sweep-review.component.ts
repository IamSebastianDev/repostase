import { derived, grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { Stat } from '../shared/stat.component.js';
import { LeftAlone } from './left-alone.component.js';
import { ReviewRow } from './review-row.component.js';
import type { PlannedRepo, SweepPlan } from './sweep-plan.js';
import '../shared/button.css';

type SweepReviewProps = {
  readonly plan: SweepPlan;
  readonly now: number;
  /** How many repositories could not be scanned. */
  readonly failures: number;
  readonly onCancel: () => void;
  /** Receives the paths of the repositories left checked. */
  readonly onConfirm: (repos: string[]) => void;
};

const totalBytes = (repos: readonly PlannedRepo[]) => repos.reduce((sum, repo) => sum + repo.bytes, 0);
const countRepos = (count: number) => `${count} ${count === 1 ? 'repository' : 'repositories'}`;

/** The dry run, shown in full before anything is deleted. */
export const SweepReview = ({ plan, now, failures, onCancel, onConfirm }: SweepReviewProps) => {
  // Everything starts out checked. Which stay that way matters only here, so the
  // state lives in this component.
  const unchecked = grain<ReadonlySet<string>>(new Set());
  const chosen = derived(unchecked, (excluded) => plan.items.filter((repo) => !excluded.has(repo.path)));
  const toggle = (path: string) => (checked: boolean) =>
    unchecked.update((current) => {
      const next = new Set(current);
      next[checked ? 'delete' : 'add'](path);
      return next;
    });

  const largestFirst = plan.items.toSorted((a, b) => b.bytes - a.bytes);
  const freed = derived(chosen, (repos) => formatBytes(totalBytes(repos)));
  const action = derived(chosen, (repos) => `Sweep ${countRepos(repos.length)} · ${formatBytes(totalBytes(repos))}`);
  const confirm = () => onConfirm(chosen().map((repo) => repo.path));

  return html`
    <section class="flex h-full w-full flex-col">
      <header class="px-7 pt-6 pb-4">
        <h2 class="m-0 text-xl font-semibold">Review sweep</h2>
        <p class="text-muted mt-1.5 mb-0 text-sm">
          Nothing is deleted until you confirm. Only regenerable build output is removed, permanently.
        </p>
      </header>

      <div class="flex flex-wrap gap-3 px-7">
        ${Stat({ label: 'Repositories', value: derived(chosen, (repos) => repos.length) })}
        ${Stat({ label: 'Will be freed', value: freed, highlighted: true })}
        ${Stat({ label: 'Source files touched', value: 0 })}
      </div>

      <p class="bg-raised text-ink-soft mx-7 mt-4 mb-0 rounded-lg px-4 py-3 text-sm">
        Tracked files, uncommitted changes and ignored files the app does not recognise (like
        <span class="font-mono">.env</span>) always stay. Each folder is matched to a manifest, such as
        <span class="font-mono">target/</span> next to a <span class="font-mono">Cargo.toml</span>.
      </p>

      <div class="min-h-0 flex-1 overflow-auto overscroll-none px-7 pt-2">
        ${plan.items.length === 0 ? html`<p class="text-muted text-sm">Nothing to sweep right now.</p>` : null}
        ${largestFirst.map((repo) => ReviewRow({ repo, now, onToggle: toggle(repo.path) }))}
        ${LeftAlone({ kept: plan.kept, skipped: plan.skipped, failures })}
      </div>

      <footer class="border-line flex flex-wrap items-center justify-end gap-3 border-t px-7 py-4">
        <button type="button" class="button" data-part="cancel" ${on('click', onCancel)}>Cancel</button>
        <button
          type="button"
          class="button"
          data-variant="primary"
          data-part="confirm"
          disabled="${derived(chosen, (repos) => repos.length === 0)}"
          ${on('click', confirm)}
        >
          ${action}
        </button>
      </footer>
    </section>
  `;
};
