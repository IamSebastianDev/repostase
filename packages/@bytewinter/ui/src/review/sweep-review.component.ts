import { derived, grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import { checkedWhen } from '../shared/checked-when.directive.js';
import { formatBytes } from '../shared/format-bytes.js';
import { LeftAlone } from './left-alone.component.js';
import { ReviewGroup } from './review-group.component.js';
import type { PlannedRepo, SweepPlan } from './sweep-plan.js';
import '../shared/button.css';
import '../shared/segmented.css';
import './sweep-review.component.css';

type SweepReviewProps = {
  readonly plan: SweepPlan;
  readonly roots: readonly string[];
  readonly now: number;
  /** How many repositories could not be scanned. */
  readonly failures: number;
  /** Starts with active repositories checked: for a review the user asked for by name. */
  readonly checkActive?: boolean;
  readonly onCancel: () => void;
  /** Receives the paths of the repositories left checked. */
  readonly onConfirm: (repos: string[]) => void;
};

const totalBytes = (repos: readonly PlannedRepo[]) => repos.reduce((sum, repo) => sum + repo.bytes, 0);
const countRepos = (count: number) => `${count} ${count === 1 ? 'repository' : 'repositories'}`;

/** The dry run, shown in full before anything is deleted. */
export const SweepReview = (props: SweepReviewProps) => {
  const { plan, roots, now, failures, checkActive = false, onCancel, onConfirm } = props;
  const all = [...plan.items, ...plan.active];

  // Stale repositories start out checked, active ones do not. Which stay that way
  // matters only here, so the state lives in this component.
  const initially = checkActive ? all : plan.items;
  const picked = grain<ReadonlySet<string>>(new Set(initially.map((repo) => repo.path)));
  const chosen = derived(picked, (paths) => all.filter((repo) => paths.has(repo.path)));
  const read = (container: Element) => {
    const boxes = [...container.querySelectorAll<HTMLInputElement>('input[data-repo]:checked')];
    picked.set(new Set(boxes.map((box) => box.dataset['repo']!)));
  };

  // Without anything stale the review opens on the active ones.
  const opensOnActive = plan.items.length === 0 && plan.active.length > 0;
  const tabs = [
    { kind: 'stale' as const, label: 'Stale', repos: plan.items, open: !opensOnActive },
    { kind: 'active' as const, label: 'Active', repos: plan.active, open: opensOnActive },
  ];

  const action = derived(chosen, (repos) => `Sweep ${countRepos(repos.length)} · ${formatBytes(totalBytes(repos))}`);
  const warning = derived(chosen, (repos) => {
    const active = repos.filter((repo) => repo.active).length;
    return active > 0 ? `Includes ${active} active ${active === 1 ? 'repository' : 'repositories'}.` : '';
  });
  const confirm = () => onConfirm(chosen().map((repo) => repo.path));

  const changed = on('change', ({ currentTarget }) => read(currentTarget as Element));

  return html`
    <section class="sweep-review" ${changed}>
      <header class="border-line border-b px-4 pt-3 pb-3">
        <h2 class="m-0 text-base font-semibold">Review sweep</h2>
        <p class="text-muted mt-1 mb-0 text-sm">
          Nothing is deleted until you confirm. Only build output goes, permanently.
        </p>
        <details class="text-muted mt-1 text-sm">
          <summary>What always stays?</summary>
          <p class="text-ink-soft mt-2 mb-0">
            Tracked files, uncommitted changes and ignored files the app does not recognise (like
            <span class="font-mono">.env</span>). Each folder is matched to a manifest, such as
            <span class="font-mono">target/</span> next to a <span class="font-mono">Cargo.toml</span>.
          </p>
        </details>
        <div class="segmented tabs mt-3 w-fit">
          ${tabs.map(
            ({ kind, label, repos, open }) =>
              html`<label>
                <input type="radio" name="review-tab" value="${kind}" ${checkedWhen(open)} />
                ${label}
                <span class="count">${repos.length} · ${formatBytes(totalBytes(repos))}</span>
              </label>`,
          )}
        </div>
      </header>

      <div class="min-h-0 flex-1 overflow-auto overscroll-none px-4">
        ${tabs.map(({ kind, repos }) =>
          ReviewGroup({
            kind,
            repos,
            roots,
            now,
            checked: kind === 'stale' || checkActive,
            onSetAll: read,
          }),
        )}
        ${LeftAlone({ kept: plan.kept, skipped: plan.skipped, failures })}
      </div>

      <footer class="bg-chrome border-sunken flex flex-wrap items-center justify-end gap-2 border-t px-4 py-2.5">
        <p class="text-warning m-0 mr-auto text-sm" data-part="warning">${warning}</p>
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
