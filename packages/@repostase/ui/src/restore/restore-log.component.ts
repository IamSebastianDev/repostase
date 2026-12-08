import { derived, type Grain } from '@grainular/grains';
import { html, on } from '@grainular/nord';
import '../shared/button.css';
import './restore-log.component.css';

type RestoreLogProps = {
  readonly repo: string;
  /** What the build tools printed so far. */
  readonly lines: Grain<readonly string[]>;
  /** How long the rebuild has been running. */
  readonly seconds: Grain<number>;
  /** `null` while running, then how it ended. */
  readonly ending: Grain<string | null>;
  readonly onStop: () => void;
  readonly onDone: () => void;
};

/** A running rebuild with its output. */
export const RestoreLog = ({ repo, lines, seconds, ending, onStop, onDone }: RestoreLogProps) => html`
  <section class="restore-log" data-ended="${derived(ending, (message) => message !== null || null)}">
    <header class="flex flex-wrap items-baseline justify-between gap-3">
      <h2 class="m-0 text-base font-semibold">Restoring</h2>
      <span class="text-muted text-xs tabular-nums">${derived(seconds, (value) => `${value}s`)}</span>
    </header>
    <p class="text-muted m-0 font-mono text-xs break-all">${repo}</p>
    <div class="output">
      <pre>${derived(lines, (output) => output.join('\n'))}</pre>
    </div>
    <footer class="flex flex-wrap items-center justify-end gap-3">
      <p class="m-0 flex-1 text-sm">${derived(ending, (message) => message ?? '')}</p>
      <button type="button" class="button" data-part="stop" ${on('click', onStop)}>Cancel</button>
      <button type="button" class="button" data-part="done" data-variant="primary" ${on('click', onDone)}>Done</button>
    </footer>
  </section>
`;
