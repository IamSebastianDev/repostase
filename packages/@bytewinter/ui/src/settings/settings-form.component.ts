import { html, on } from '@grainular/nord';
import { checkedWhen } from '../shared/checked-when.directive.js';
import { parseRules } from './custom-rules.js';
import { RulesSection } from './rules-section.component.js';
import type { RuleChoice, Settings } from './settings.js';
import { themes } from './themes.js';
import '../shared/button.css';
import './settings-form.component.css';

type SettingsFormProps = {
  readonly settings: Settings;
  /** The built-in toolchains. */
  readonly ecosystems: readonly RuleChoice[];
  readonly roots: readonly string[];
  readonly pins: readonly string[];
  readonly error: string | null;
  /** Whether the app starts when the user logs in. */
  readonly autostart: boolean;
  readonly onSave: (settings: Settings, autostart: boolean) => void;
  readonly onAddFolder: () => void;
  readonly onRemoveFolder: (folder: string) => void;
  readonly onUnpin: (repo: string) => void;
  readonly onBack: () => void;
};

// The browser validates the fields before `submit` fires, and `FormData` reads
// them, so nothing here has to track what is typed.
const read = (form: HTMLFormElement, current: Settings, ecosystems: readonly RuleChoice[]) => {
  const data = new FormData(form);
  // Only what the user flipped is recorded, so the rest keeps following the defaults.
  const checked = new Set(data.getAll('ecosystem'));
  const flipped = ecosystems.filter(({ name, enabled }) => checked.has(name) !== enabled);
  const toggled = Object.fromEntries(flipped.map(({ name }) => [name, checked.has(name)]));
  const settings: Settings = {
    staleAfterDays: Number(data.get('staleAfterDays')),
    scanEveryHours: Number(data.get('scanEveryHours')),
    mode: data.get('mode') as Settings['mode'],
    paused: data.has('paused'),
    editor: String(data.get('editor')).trim(),
    theme: String(data.get('theme')),
    rules: { toggled: { ...current.rules.toggled, ...toggled }, custom: parseRules(String(data.get('custom'))) },
  };

  return { settings, autostart: data.has('autostart') };
};

/** Everything the user can choose. */
export const SettingsForm = (props: SettingsFormProps) => {
  const { settings, ecosystems, autostart, roots, pins, error, onSave, onUnpin, onBack } = props;
  const { onAddFolder, onRemoveFolder } = props;
  const submit = on('submit', (event) => {
    event.preventDefault();
    const chosen = read(event.target as HTMLFormElement, settings, ecosystems);
    onSave(chosen.settings, chosen.autostart);
  });

  return html`
    <form class="settings-form" ${submit}>
      <h2 class="m-0 text-base font-semibold">Settings</h2>

      <section>
        <h3>Folders</h3>
        <div>
          <ul class="paths">
            ${roots.length === 0 ? html`<li class="text-muted">No folders.</li>` : null}
            ${roots.map(
              (folder) =>
                html`<li>
                  <span class="min-w-0 font-mono text-xs break-all">${folder}</span>
                  <button type="button" data-part="remove-folder" ${on('click', () => onRemoveFolder(folder))}>
                    Remove
                  </button>
                </li>`,
            )}
          </ul>
          <button type="button" class="button self-start" data-part="add-folder" ${on('click', onAddFolder)}>
            Add folder…
          </button>
        </div>
      </section>

      <section>
        <h3>Schedule</h3>
        <div>
          <label class="field">
            <span>
              Stale after
              <small>Days without activity</small>
            </span>
            <input type="number" name="staleAfterDays" min="1" required value="${settings.staleAfterDays}" />
          </label>
          <label class="field">
            <span>
              Scan every
              <small>Hours</small>
            </span>
            <input type="number" name="scanEveryHours" min="1" required value="${settings.scanEveryHours}" />
          </label>
          <fieldset>
            <legend>After a scheduled scan</legend>
            <label class="check">
              <input type="radio" name="mode" value="review" ${checkedWhen(settings.mode === 'review')} />
              Notify me
            </label>
            <label class="check">
              <input type="radio" name="mode" value="automatic" ${checkedWhen(settings.mode === 'automatic')} />
              Sweep stale repositories (deletes permanently)
            </label>
          </fieldset>
          <label class="check">
            <input type="checkbox" name="paused" checked="${settings.paused}" />
            Pause the schedule
          </label>
          <label class="check">
            <input type="checkbox" name="autostart" checked="${autostart}" />
            Open at login
          </label>
        </div>
      </section>

      ${RulesSection({ choices: ecosystems, rules: settings.rules })}

      <section>
        <h3>Appearance</h3>
        <div>
          <fieldset>
            <legend>Theme</legend>
            ${Object.entries(themes).map(
              ([name, label]) =>
                html`<label class="check">
                  <input type="radio" name="theme" value="${name}" ${checkedWhen(settings.theme === name)} />
                  ${label}
                </label>`,
            )}
          </fieldset>
        </div>
      </section>

      <section>
        <h3>Editor</h3>
        <div>
          <label class="field">
            <span>
              Application
              <small>Leave empty to use an installed editor.</small>
            </span>
            <input type="text" name="editor" placeholder="Visual Studio Code" value="${settings.editor}" />
          </label>
        </div>
      </section>

      <section>
        <h3>Pinned</h3>
        <div>
          <ul class="paths">
            ${pins.length === 0 ? html`<li class="text-muted">No pinned repositories.</li>` : null}
            ${pins.map(
              (repo) =>
                html`<li>
                  <span class="min-w-0 font-mono text-xs break-all">${repo}</span>
                  <button type="button" data-part="unpin" ${on('click', () => onUnpin(repo))}>Unpin</button>
                </li>`,
            )}
          </ul>
          <small>Pinned repositories are never swept.</small>
        </div>
      </section>

      ${error ? html`<p class="text-warning m-0 text-sm">${error}</p>` : null}

      <footer>
        <button type="button" class="button" ${on('click', onBack)}>Cancel</button>
        <button type="submit" class="button" data-variant="primary">Save</button>
      </footer>
    </form>
  `;
};
