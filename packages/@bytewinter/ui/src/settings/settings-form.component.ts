import { html, on } from '@grainular/nord';
import { Panel } from '../shared/panel.component.js';
import { checkedWhen } from './checked-when.directive.js';
import type { Settings } from './settings.js';
import '../shared/button.css';
import './settings-form.component.css';

type SettingsFormProps = {
  readonly settings: Settings;
  readonly roots: readonly string[];
  readonly pins: readonly string[];
  readonly error: string | null;
  /** Whether the app starts when the user logs in. */
  readonly autostart: boolean;
  readonly onSave: (settings: Settings, autostart: boolean) => void;
  readonly onChoose: () => void;
  readonly onUnpin: (repo: string) => void;
  readonly onBack: () => void;
};

// The browser validates the fields before `submit` fires, and `FormData` reads
// them, so nothing here has to track what is typed.
const read = (form: HTMLFormElement) => {
  const data = new FormData(form);
  const settings: Settings = {
    staleAfterDays: Number(data.get('staleAfterDays')),
    scanEveryHours: Number(data.get('scanEveryHours')),
    mode: data.get('mode') as Settings['mode'],
    paused: data.has('paused'),
  };

  return { settings, autostart: data.has('autostart') };
};

/** Everything the user can choose. */
export const SettingsForm = (props: SettingsFormProps) => {
  const { settings, autostart, roots, pins, error, onSave, onChoose, onUnpin, onBack } = props;
  const submit = on('submit', (event) => {
    event.preventDefault();
    const chosen = read(event.target as HTMLFormElement);
    onSave(chosen.settings, chosen.autostart);
  });

  return Panel({
    children: html`
      <form class="settings-form" ${submit}>
        <h2 class="m-0 text-base font-semibold">Settings</h2>

        <div class="field">
          <span class="min-w-0 font-mono text-xs break-all">${roots.join(', ')}</span>
          <button type="button" class="button" ${on('click', onChoose)}>Change folder…</button>
        </div>

        <label class="field">
          <span>Stale after days without activity</span>
          <input type="number" name="staleAfterDays" min="1" required value="${settings.staleAfterDays}" />
        </label>
        <label class="field">
          <span>Scan every (hours)</span>
          <input type="number" name="scanEveryHours" min="1" required value="${settings.scanEveryHours}" />
        </label>

        <fieldset>
          <legend>When a scheduled scan finds stale build output</legend>
          <label>
            <input type="radio" name="mode" value="review" ${checkedWhen(settings.mode === 'review')} />
            Tell me, and wait for my review
          </label>
          <label>
            <input type="radio" name="mode" value="automatic" ${checkedWhen(settings.mode === 'automatic')} />
            Delete it without asking, permanently
          </label>
        </fieldset>

        <label class="check">
          <input type="checkbox" name="paused" checked="${settings.paused}" />
          Pause the schedule
        </label>
        <label class="check">
          <input type="checkbox" name="autostart" checked="${autostart}" />
          Start at login, in the menu bar
        </label>

        <div>
          <div class="text-muted text-xs">Pinned repositories, never swept</div>
          <ul class="pins">
            ${pins.length === 0 ? html`<li class="text-muted">None. Pin one from the dashboard.</li>` : null}
            ${pins.map(
              (repo) =>
                html`<li>
                  <span class="min-w-0 font-mono text-xs break-all">${repo}</span>
                  <button type="button" data-part="unpin" ${on('click', () => onUnpin(repo))}>Unpin</button>
                </li>`,
            )}
          </ul>
        </div>

        ${error ? html`<p class="text-warning m-0 text-sm">${error}</p>` : null}

        <div class="flex flex-wrap justify-end gap-3">
          <button type="button" class="button" ${on('click', onBack)}>Cancel</button>
          <button type="submit" class="button" data-variant="primary">Save</button>
        </div>
      </form>
    `,
  });
};
