import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { DeleteReview } from '../../src/removal/delete-review.component.js';
import type { RemovalPreview } from '../../src/removal/removal-preview.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};
const clean: RemovalPreview = { path: '/code/atlas', bytes: 3_000_000_000, losses: [], blocked: null };
const risky: RemovalPreview = {
  ...clean,
  losses: [
    { kind: 'uncommitted', files: 2 },
    { kind: 'ignored', paths: ['.env'] },
  ],
};

// Confirming resolves a real promise, so a test can read whether it was asked for.
const show = (preview: RemovalPreview) => {
  const { promise: confirmed, resolve } = Promise.withResolvers<void>();
  mount(() => DeleteReview({ preview, onCancel: nothing, onConfirm: () => resolve() }), { to: document.body });

  return confirmed.then(() => 'deleted');
};

const part = (name: string) => document.querySelector<HTMLElement>(`[data-part="${name}"]`);
const settled = (confirmed: Promise<string>) => Promise.race([confirmed, Promise.resolve('waiting')]);

test('a repository with nothing of its own is deleted with one confirmation', async () => {
  const confirmed = show(clean);

  part('confirm')!.click();

  expect(await confirmed).toBe('deleted');
});

test('work that exists nowhere else is listed and has to be accepted first', async () => {
  const confirmed = show(risky);

  expect(part('losses')!.textContent).toContain('2 uncommitted files');
  expect(part('losses')!.textContent).toContain('.env');
  part('confirm')!.click();
  expect(await settled(confirmed)).toBe('waiting');
  part('understood')!.click();
  part('confirm')!.click();
  expect(await confirmed).toBe('deleted');
});

test('a repository that may not be deleted offers no way to', () => {
  void show({ ...clean, blocked: 'It is pinned, or shares its folder with a pinned repository.' });

  expect(part('blocked')!.textContent).toContain('pinned');
  expect(part('confirm')).toBeNull();
});
