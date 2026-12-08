import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { Dashboard } from '../../src/dashboard/dashboard.component.js';
import { query } from '../../src/rail/query.js';
import { railOpen } from '../../src/rail/rail-open.js';
import { section } from '../../src/rail/section.js';
import { tableSort } from '../../src/dashboard/table-sort.js';
import { overview } from '../fixtures/overview.js';

// The navigation remembers what was picked, so each test starts it over.
afterEach(() => {
  document.body.replaceChildren();
  section.set('overview');
  query.set('');
  railOpen.set(true);
  tableSort.set({ column: 5, descending: true });
});

const nothing = () => {};

// The row actions resolve real promises, so a test can read which repository they
// were asked to act on.
const show = (shown = overview) => {
  const swept = Promise.withResolvers<string>();
  const restored = Promise.withResolvers<string>();
  const opened = Promise.withResolvers<string>();
  const deleted = Promise.withResolvers<string>();
  const rowActions = { onOpen: opened.resolve, onSweep: swept.resolve, onRestore: restored.resolve };
  const actions = { ...rowActions, onPin: nothing, onDelete: deleted.resolve };
  const props = { overview: shown, now: overview.scannedAt, error: null, actions };
  mount(
    () => Dashboard({ ...props, onSettings: nothing, onRescan: nothing, onReview: nothing, onGrantAccess: nothing }),
    {
      to: document.body,
    },
  );

  const asked = { swept: swept.promise, restored: restored.promise, opened: opened.promise };

  return { ...asked, deleted: deleted.promise };
};

const button = (repo: string) => document.querySelector<HTMLButtonElement>(`[data-repo="${repo}"] .row-action`);

const text = (selector: string) => document.querySelector(selector)!.textContent.replace(/\s+/g, ' ').trim();

test('what is offered for sweeping counts only the build output of stale repositories', () => {
  show();

  expect(text('[data-part="review"]')).toBe('Sweep 3.0 GB…');
  expect(text('[data-part="sweep-all"]')).toBe('Sweep 3.0 GB…');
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

const railLabel = () => document.querySelector<HTMLElement>('.rail .label')!;

test('the navigation folds down to its icons', async () => {
  show();
  const toggle = document.querySelector<HTMLButtonElement>('[data-part="toggle-rail"]')!;

  const open = railLabel().offsetParent;
  toggle.click();

  expect(open).not.toBeNull();
  await expect.poll(() => railLabel().offsetParent).toBeNull();
});

test('the overview comes first and leads to the repositories', async () => {
  show();
  document.querySelector<HTMLInputElement>('[name="repo-filter"][value="overview"]')!.click();
  await expect.poll(() => visible().length).toBe(0);

  document.querySelector<HTMLButtonElement>('[data-part="states"] [data-entry="Stale"]')!.click();

  await expect.poll(() => visible().length).toBe(1);
});

test('folders the scan could not read are named', () => {
  show({ ...overview, unreadable: ['/code/private'] });

  expect(text('[data-part="access"]')).toContain('1 folder could not be read');
  expect(text('[data-part="access"]')).toContain('/code/private');
});

test('a column header orders the repositories, and again the other way round', async () => {
  show();
  const names = () =>
    [...document.querySelectorAll<HTMLElement>('.repo-table tbody .name')].map((cell) => cell.dataset['value']!);
  const header = () => document.querySelector<HTMLButtonElement>('.repo-table th button')!;
  const ascending = names().toSorted((a, b) => a.localeCompare(b));

  header().click();
  await expect.poll(names).toEqual(ascending);
  expect(header().parentElement!.dataset['sorted']).toBe('up');

  header().click();
  await expect.poll(names).toEqual(ascending.toReversed());
});

test('the history says what each sweep removed', () => {
  show();

  expect(text('.sweep-log summary')).toContain('1 folder in 1 repository');
  expect(text('.sweep-log summary')).toContain('12.0 GB');
  expect(text('.sweep-log li')).toContain('ember target/ 12.0 GB');
});

test('the build output chart leads to a repository', async () => {
  const { opened } = show();

  document.querySelector<HTMLButtonElement>('[data-part="output"] [data-entry="atlas"]')!.click();

  expect(await opened).toBe('/code/atlas');
});

test('a repository can be asked to be deleted from its row', async () => {
  const { deleted } = show();

  document.querySelector<HTMLButtonElement>('[data-repo="/code/ember"] [data-part="delete"]')!.click();

  expect(await deleted).toBe('/code/ember');
});
