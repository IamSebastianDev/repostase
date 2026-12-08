import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { SweepReview } from '../../src/review/sweep-review.component.js';
import { now, plan } from '../fixtures/plan.js';

afterEach(() => document.body.replaceChildren());

// The confirm callback resolves a real promise, so a test can read what the review
// would hand on to be deleted.
const review = (checkActive = false) => {
  const { promise: confirmed, resolve } = Promise.withResolvers<string[]>();
  const props = { plan, roots: ['/code'], now, failures: 0, checkActive, onCancel: () => {}, onConfirm: resolve };
  mount(() => SweepReview(props), { to: document.body });

  return confirmed;
};

const text = () => document.body.textContent.replace(/\s+/g, ' ');
const confirmButton = () => document.querySelector<HTMLButtonElement>('[data-part="confirm"]')!;
const checkbox = (repo: string) => document.querySelector<HTMLInputElement>(`[data-repo="${repo}"]`)!;

test('everything that would be deleted is listed with its size', () => {
  void review();

  expect(text()).toContain('target/ 3.0 GB');
  expect(text()).toContain('web/node_modules/ 500.0 MB');
  expect(text()).toContain('dist/ 200.0 MB');
  expect(confirmButton().textContent).toContain('Sweep 2 repositories · 3.7 GB');
});

test('what stays behind is said, with the reason', () => {
  void review();

  expect(text()).toContain('2 uncommitted files (kept)');
  expect(text()).toContain('Kept /code/cedar/.build/ (70.0 MB): unpushed commits in .build/checkouts/lib');
  expect(text()).toContain('no permission to remove /code/delta/node_modules/cache');
  expect(text()).toContain('Skipped: 1 pinned, 1 building');
});

test('only the repositories left checked are confirmed', async () => {
  const confirmed = review();

  checkbox('/code/atlas').click();
  await expect.poll(() => confirmButton().textContent).toContain('Sweep 1 repository · 200.0 MB');
  confirmButton().click();

  expect(await confirmed).toEqual(['/code/beacon']);
});

test('nothing can be confirmed once nothing is checked', async () => {
  void review();

  checkbox('/code/atlas').click();
  checkbox('/code/beacon').click();

  await expect.poll(() => confirmButton().disabled).toBe(true);
});

test('an active repository is not swept unless the user checks it', async () => {
  const confirmed = review();

  expect(checkbox('/code/current').checked).toBe(false);
  checkbox('/code/current').click();
  await expect.poll(() => confirmButton().textContent).toContain('Sweep 3 repositories · 4.5 GB');
  expect(text()).toContain('Includes 1 active repository.');
  confirmButton().click();

  expect(await confirmed).toContain('/code/current');
});

test('a review asked for by name starts with the active repository checked', () => {
  void review(true);

  expect(checkbox('/code/current').checked).toBe(true);
});

const stale = (part: string) => document.querySelector<HTMLButtonElement>(`[data-kind="stale"] [data-part="${part}"]`)!;

test('a whole group can be unchecked and checked again at once', async () => {
  void review();

  stale('none').click();
  await expect.poll(() => confirmButton().disabled).toBe(true);
  stale('all').click();

  await expect.poll(() => confirmButton().textContent).toContain('Sweep 2 repositories · 3.7 GB');
});
