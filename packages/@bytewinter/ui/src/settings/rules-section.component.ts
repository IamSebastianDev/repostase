import { html } from '@grainular/nord';
import { printRules } from './custom-rules.js';
import type { RuleChoice, Rules } from './settings.js';
import { rulesField } from './rules-field.directive.js';

type RulesSectionProps = {
  readonly choices: readonly RuleChoice[];
  readonly rules: Rules;
};

/** What counts as build output: the toolchains and the user's own folders. */
export const RulesSection = ({ choices, rules }: RulesSectionProps) => html`
  <section>
    <h3>Build output</h3>
    <div>
      <ul class="rules">
        ${choices.map(
          ({ name, directories, markers, enabled }) =>
            html`<li>
              <label class="check">
                <input type="checkbox" name="ecosystem" value="${name}" checked="${enabled}" />
                <span class="w-14 shrink-0">${name}</span>
                <small>${directories.join(', ')} next to ${markers.join(' or ')}</small>
              </label>
            </li>`,
        )}
      </ul>
      <label>
        Custom folders
        <small>One per line: folder name, then the file next to it.</small>
        <textarea
          name="custom"
          rows="3"
          spellcheck="false"
          placeholder="_build mix.exs"
          ${rulesField(printRules(rules.custom))}
        ></textarea>
      </label>
      <small>
        Only folders ignored by git are deleted. Restore does not rebuild dist, build, CMake or custom folders.
      </small>
    </div>
  </section>
`;
