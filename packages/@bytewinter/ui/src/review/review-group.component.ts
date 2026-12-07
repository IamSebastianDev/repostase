import { html, on } from '@grainular/nord';
import { ReviewRow } from './review-row.component.js';
import type { PlannedRepo } from './sweep-plan.js';

type ReviewGroupProps = {
  readonly kind: 'stale' | 'active';
  readonly repos: readonly PlannedRepo[];
  readonly roots: readonly string[];
  readonly now: number;
  readonly checked: boolean;
  /** Told after all boxes of the group were set at once, with the review around them. */
  readonly onSetAll: (review: Element) => void;
};

const notes: Record<ReviewGroupProps['kind'], string> = {
  stale: 'Untouched for a while. A scheduled sweep takes these.',
  active: 'Recently worked on. Never swept by itself; check what you want gone.',
};

// The boxes are the state, so selecting all is just checking each of them.
const setAll = (checked: boolean, then: (review: Element) => void) =>
  on('click', ({ target }) => {
    const group = (target as HTMLElement).closest('.review-group')!;
    for (const box of group.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')) box.checked = checked;
    then(group.closest('.sweep-review')!);
  });

/** The repositories of one kind, to check one by one or all at once. */
export const ReviewGroup = ({ kind, repos, roots, now, checked, onSetAll }: ReviewGroupProps) => html`
  <div class="review-group" data-kind="${kind}">
    <div class="flex flex-wrap items-center justify-between gap-3 py-2">
      <p class="text-muted m-0 text-xs">${notes[kind]}</p>
      <span class="flex gap-4">
        <button type="button" class="select" data-part="all" ${setAll(true, onSetAll)}>Select all</button>
        <button type="button" class="select" data-part="none" ${setAll(false, onSetAll)}>Select none</button>
      </span>
    </div>
    ${repos.length === 0 ? html`<p class="text-muted text-sm">Nothing to sweep here.</p>` : null}
    ${repos.toSorted((a, b) => b.bytes - a.bytes).map((repo) => ReviewRow({ repo, roots, now, checked }))}
  </div>
`;
