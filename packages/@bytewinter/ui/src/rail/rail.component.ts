import { derived } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import type { OverviewRepo } from '../dashboard/overview.js';
import { stateNames, states } from '../dashboard/state-names.js';
import { checkedWhen } from '../shared/checked-when.directive.js';
import { Icon } from './icon.component.js';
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
    { value: 'all', label: 'All repositories', count: repos.length },
    ...byState.filter(({ count }) => count > 0),
    { value: 'insights', label: 'Insights' },
  ];
};

/** The icon rail on the left, which opens to show what its entries are called. */
export const Rail = ({ repos, away, onSettings, onBrowse }: RailProps) => {
  const entries = entriesOf(repos);
  // The picked state may be gone, such as after unpinning the last repository.
  if (!entries.some(({ value }) => value === section())) section.set('all');

  const pick = (value: Section) =>
    on('change', () => {
      section.set(value);
      onBrowse?.();
    });
  const toggle = on('click', () => railOpen.update((open) => !open));
  const open = derived(railOpen, (value) => value || null);

  return html`
    <nav class="rail" data-open="${open}">
      <button type="button" data-part="toggle-rail" title="Expand or collapse" ${toggle}>
        ${Icon('toggle')}<span class="label">Collapse</span>
      </button>
      ${entries.map(
        ({ value, label, count }) =>
          html`<label title="${label}">
            <input
              type="radio"
              name="repo-filter"
              value="${value}"
              ${checkedWhen(!away && value === section())}
              ${pick(value)}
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
