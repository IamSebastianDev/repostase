import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { TrayPopover } from '../../src/tray/tray-popover.component.js';
import { overview } from '../fixtures/overview.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};

// The sweep resolves a real promise, so a test can read whether it was asked for.
const show = () => {
  const { promise: swept, resolve } = Promise.withResolvers<void>();
  const props = { overview, now: overview.scannedAt, status: null, busy: false, onSweepNow: () => resolve() };
  mount(() => TrayPopover({ ...props, onReview: nothing, onOpen: nothing, onQuit: nothing }), { to: document.body });

  return swept.then(() => 'swept');
};

const part = (name: string) => document.querySelector<HTMLElement>(`[data-part="${name}"]`)!;

test('only stale repositories count towards what can be reclaimed', () => {
  void show();

  expect(part('amount').textContent).toBe('3.0 GB');
  expect(document.body.textContent).toContain('atlas');
  expect(document.body.textContent).not.toContain('current');
});

test('one click does not delete anything, the second one does', async () => {
  const swept = show();

  part('sweep-now').click();
  const afterOne = await Promise.race([swept, Promise.resolve('waiting')]);
  await expect.poll(() => part('sweep-now').textContent).toContain('Delete 3.0 GB?');
  part('sweep-now').click();

  expect(afterOne).toBe('waiting');
  expect(await swept).toBe('swept');
});
