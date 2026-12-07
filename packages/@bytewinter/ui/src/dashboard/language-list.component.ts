import { html } from '@grainular/nord';
import { formatCount } from '../shared/format-count.js';
import type { Language } from './overview.js';

const shown = 6;

/** The biggest languages by lines of code. */
export const LanguageList = ({ languages, total }: { languages: readonly Language[]; total: number }) => html`
  <section class="dashboard-card flex min-w-80 flex-1 flex-col gap-3.5">
    <h3>Languages by lines</h3>
    <ul class="m-0 flex list-none flex-col gap-2 p-0 text-sm">
      ${languages.slice(0, shown).map(
        ({ name, lines }) =>
          html`<li class="flex items-center gap-2.5">
            <span class="text-muted w-24 truncate">${name}</span>
            <span class="bg-raised h-2 flex-1 overflow-hidden rounded-full">
              <span class="bg-source block h-full" style="width: ${(lines / Math.max(total, 1)) * 100}%"></span>
            </span>
            <span class="w-14 text-right font-mono">${formatCount(lines)}</span>
          </li>`,
      )}
    </ul>
  </section>
`;
