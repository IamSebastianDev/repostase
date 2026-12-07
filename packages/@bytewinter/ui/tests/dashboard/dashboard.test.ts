import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { Dashboard } from '../../src/dashboard/dashboard.component.js';
import { overview } from '../fixtures/overview.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};

// The row actions resolve real promises, so a test can read which repository they
// were asked to act on.
const show = () => {
  const swept = Promise.withResolvers<string>();
  const restored = Promise.withResolvers<string>();
  const actions = { onSweep: swept.resolve, onRestore: restored.resolve, onPin: nothing };
  const props = { overview, now: overview.scannedAt, error: null, actions };
  mount(() => Dashboard({ ...props, onSettings: nothing, onRescan: nothing, onReview: nothing }), {
    to: document.body,
  });

  return { swept: swept.promise, restored: restored.promise };
};

const button = (repo: string) => document.querySelector<HTMLButtonElement>(`[data-repo="${repo}"] .row-action`);

const text = (selector: string) => document.querySelector(selector)!.textContent.replace(/\s+/g, ' ').trim();

test('the sweep button counts only the build output of stale repositories', () => {
  show();

  expect(text('[data-part="review"]')).toBe('Review sweep · 3.0 GB');
});

test('every repository is listed with its sizes and where it stands', () => {
  show();

  expect(text('[data-repo="/code/atlas"]')).toContain('3.0 GB');
  expect(text('[data-repo="/code/atlas"]')).toContain('Stale');
  expect(text('[data-repo="/code/current"]')).toContain('Active');
  expect(text('[data-repo="/code/ember"]')).toContain('Swept');
});

test('a stale repository can be swept and a swept one restored, an active one neither', async () => {
  const { swept, restored } = show();

  button('/code/atlas')!.click();
  button('/code/ember')!.click();

  expect(await swept).toBe('/code/atlas');
  expect(await restored).toBe('/code/ember');
  expect(button('/code/current')).toBeNull();
});

test('the sweeps so far are added up and marked in the history', () => {
  show();

  expect(text('[data-part="reclaimed"]')).toBe('Reclaimed to date: 12.0 GB over 1 sweep');
  expect(document.body.textContent).toContain('Sweep −12.0 GB');
});
