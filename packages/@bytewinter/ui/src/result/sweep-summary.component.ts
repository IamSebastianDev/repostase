import { html, on } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import { Panel } from '../shared/panel.component.js';
import type { SweepResult } from './sweep-result.js';
import '../shared/button.css';

type SweepSummaryProps = {
  readonly result: SweepResult;
  readonly onDone: () => void;
};

/** What a sweep removed, and what it left in place after all. */
export const SweepSummary = ({ result: { removed, refused }, onDone }: SweepSummaryProps) => {
  const freed = formatBytes(removed.reduce((sum, entry) => sum + entry.bytes, 0));

  return Panel({
    children: html`
      <h2 class="text-accent m-0 font-mono text-2xl font-medium">${freed} freed</h2>
      <p class="text-muted m-0 text-sm">Folders removed: ${removed.length}</p>
      ${
        refused.length > 0
          ? html`<ul
              class="text-warning m-0 max-h-60 list-none overflow-auto overscroll-none p-0 font-mono text-xs break-all"
            >
              ${refused.map(({ path, reason }) => html`<li>Left in place ${path}: ${reason}</li>`)}
            </ul>`
          : null
      }
      <button type="button" class="button justify-self-end" data-variant="primary" ${on('click', onDone)}>Done</button>
    `,
  });
};
