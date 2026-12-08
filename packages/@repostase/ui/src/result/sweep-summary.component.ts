import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { Panel } from '../shared/panel.component.js';
import type { SweepResult } from './sweep-result.js';
import '../shared/button.css';

type SweepSummaryProps = {
  readonly result: SweepResult;
  readonly onDone: () => void;
};

/** What a sweep removed, and what it did not finish. */
export const SweepSummary = ({ result: { removed, refused }, onDone }: SweepSummaryProps) => {
  // A folder that failed halfway has given back some of its space too.
  const whole = removed.reduce((sum, entry) => sum + entry.bytes, 0);
  const total = formatBytes(refused.reduce((sum, refusal) => sum + refusal.freed, whole));

  return Panel({
    children: html`
      <h2 class="m-0 text-xl font-semibold tabular-nums">${total} freed</h2>
      <p class="text-muted m-0 text-sm">Folders removed: ${removed.length}</p>
      ${
        refused.length > 0
          ? html`<ul
              class="text-warning m-0 max-h-60 list-none overflow-auto overscroll-none p-0 font-mono text-xs break-all"
            >
              ${refused.map(
                ({ path, reason, freed }) =>
                  html`<li>${freed > 0 ? 'Partly deleted' : 'Not removed'}: ${path} (${reason})</li>`,
              )}
            </ul>`
          : null
      }
      <button type="button" class="button justify-self-end" data-variant="primary" ${on('click', onDone)}>Done</button>
    `,
  });
};
