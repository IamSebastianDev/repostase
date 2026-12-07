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
  const opened = Promise.withResolvers<string>();
  const actions = { onOpen: opened.resolve, onSweep: swept.resolve, onRestore: restored.resolve, onPin: nothing };
  const props = { overview, now: overview.scannedAt, error: null, actions };
  mount(() => Dashboard({ ...props, onSettings: nothing, onRescan: nothing, onReview: nothing }), {
    to: document.body,
  });

  return { swept: swept.promise, restored: restored.promise, opened: opened.promise };
};

const button = (repo: string) => document.querySelector<HTMLButtonElement>(`[data-repo="${repo}"] .row-action`);

const text = (selector: string) => document.querySelector(selector)!.textContent.replace(/\s+/g, ' ').trim();

test('what is offered for sweeping counts only the build output of stale repositories', () => {
  show();

  expect(text('[data-part="sweepable"]')).toBe('3.0 GB');
});

test('every repository is listed with its sizes and where it stands', () => {
  show();

  expect(text('[data-repo="/code/atlas"]')).toContain('3.0 GB');
  expect(text('[data-repo="/code/atlas"]')).toContain('Stale');
  expect(text('[data-repo="/code/current"]')).toContain('Active');
  expect(text('[data-repo="/code/ember"]')).toContain('Swept');
});

test('a stale repository can be swept and a swept one restored', async () => {
  const { swept, restored } = show();

  button('/code/atlas')!.click();
  button('/code/ember')!.click();

  expect(await swept).toBe('/code/atlas');
  expect(await restored).toBe('/code/ember');
});

test('a repository opens from its name', async () => {
  const { opened } = show();

  document.querySelector<HTMLButtonElement>('[data-repo="/code/atlas"] [data-part="open"]')!.click();

  expect(await opened).toBe('/code/atlas');
});

test('an active repository can be swept by hand', async () => {
  const { swept } = show();

  button('/code/current')!.click();

  expect(await swept).toBe('/code/current');
});

const visible = () => [...document.querySelectorAll<HTMLElement>('tr[data-repo]')].filter((row) => row.offsetParent);

test('the list can be narrowed by state and by name', async () => {
  show();
  const search = document.querySelector<HTMLInputElement>('[type="search"]')!;

  document.querySelector<HTMLInputElement>('[name="repo-filter"][value="stale"]')!.click();
  await expect.poll(() => visible().map((row) => row.dataset['repo'])).toEqual(['/code/atlas']);
  document.querySelector<HTMLInputElement>('[name="repo-filter"][value="all"]')!.click();
  await expect.poll(() => visible().length).toBe(3);
  search.value = 'EMB';
  search.dispatchEvent(new Event('input', { bubbles: true }));

  await expect.poll(() => visible().map((row) => row.dataset['repo'])).toEqual(['/code/ember']);
});

test('the sweeps so far are added up and marked in the history', () => {
  show();

  expect(text('[data-part="reclaimed"]')).toBe('Reclaimed to date: 12.0 GB over 1 sweep');
  expect(document.body.textContent).toContain('Sweep −12.0 GB');
});

const railLabel = () => document.querySelector<HTMLElement>('.rail .label')!;

test('the rail opens to name its entries', async () => {
  show();
  const toggle = document.querySelector<HTMLButtonElement>('[data-part="toggle-rail"]')!;

  const closed = railLabel().offsetParent;
  toggle.click();

  expect(closed).toBeNull();
  await expect.poll(() => railLabel().offsetParent).not.toBeNull();
});
