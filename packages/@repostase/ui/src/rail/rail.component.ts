import { derived } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import type { OverviewRepo } from '../dashboard/overview.js';
import { stateNames, states } from '../dashboard/state-names.js';
import { checkedWhen } from '../shared/checked-when.directive.js';
import { Icon } from './icon.component.js';
import { query } from './query.js';
import { railOpen } from './rail-open.js';
import { section, type Section } from './section.js';
import './rail.component.css';

export type RailProps = {
  readonly repos: readonly OverviewRepo[];
  /** What is on screen when it is not one of the entries. */
  readonly away?: 'settings' | 'repository';
  readonly onSettings: () => void;
  /** Told when an entry is picked, so that another screen can make way. */
  readonly onBrowse?: () => void;
};

type Entry = { readonly value: Section; readonly label: string; readonly count?: number };

const entriesOf = (repos: readonly OverviewRepo[]): readonly Entry[] => {
  // Only states that occur are offered, so no entry leads to an empty list.
  const byState = states.map((state) => ({
    value: state,
    label: stateNames[state],
    count: repos.filter((repo) => repo.state === state).length,
  }));

  return [
    { value: 'overview', label: 'Overview' },
    { value: 'all', label: 'All repositories', count: repos.length },
    ...byState.filter(({ count }) => count > 0),
    { value: 'history', label: 'History' },
  ];
};

/** The navigation on the left, which folds down to a rail of icons. */
export const Rail = ({ repos, away, onSettings, onBrowse }: RailProps) => {
  const entries = entriesOf(repos);
  // The picked state may be gone, such as after unpinning the last repository.
  if (!entries.some(({ value }) => value === section())) section.set('all');

  const show = (value: Section) => {
    section.set(value);
    onBrowse?.();
  };
  // Folding hides the search field, and a filter nobody can see would only look
  // like missing repositories.
  const toggle = on('click', ({ currentTarget }) => {
    query.set('');
    (currentTarget as Element).parentElement!.querySelector<HTMLInputElement>('[type="search"]')!.value = '';
    railOpen.update((open) => !open);
  });
  const open = derived(railOpen, (value) => value || null);

  // Searching leads to the list. From another screen it waits for Enter, since
  // leaving that screen would take the field with it mid-word.
  const typed = on('input', ({ target }) => {
    query.set((target as HTMLInputElement).value.toLowerCase());
    if (!away && ['overview', 'history'].includes(section())) section.set('all');
  });
  const entered = on('keydown', ({ key }) => {
    if (away && key === 'Enter') show('all');
  });

  return html`
    <nav class="rail" data-open="${open}">
      <button type="button" data-part="toggle-rail" title="Toggle sidebar" ${toggle}>${Icon('toggle')}</button>
      <input
        type="search"
        placeholder="Search repositories"
        autocomplete="off"
        spellcheck="false"
        value="${query()}"
        ${typed}
        ${entered}
      />
      ${entries.map(
        ({ value, label, count }) =>
          html`<label title="${label}">
            <input
              type="radio"
              name="repo-filter"
              value="${value}"
              ${checkedWhen(!away && value === section())}
              ${on('change', () => show(value))}
            />
            ${Icon(value)}<span class="label">${label}</span>
            <span class="count">${count ?? ''}</span>
          </label>`,
      )}
      <button
        type="button"
        class="mt-auto"
        data-part="settings"
        data-current="${away === 'settings' || null}"
        title="Settings"
        ${on('click', onSettings)}
      >
        ${Icon('settings')}<span class="label">Settings</span>
      </button>
    </nav>
  `;
};
