import { Panel } from '@bytewinter/ui';
import { html, on } from '@grainular/nord';

type StartProps = {
  /** The folders to scan, none until one is chosen. */
  readonly roots: readonly string[];
  readonly error: string | null;
  readonly onChoose: () => void;
  readonly onScan: () => void;
};

/** The first screen: choose a folder and scan it. */
export const Start = ({ roots, error, onChoose, onScan }: StartProps) => {
  const chosen = roots.length > 0;

  return Panel({
    children: html`
      <h2 class="m-0 text-base font-semibold">${chosen ? 'Ready to scan' : 'Choose a folder'}</h2>
      <p class="text-muted m-0 text-sm">
        ${chosen ? 'These folders will be scanned.' : 'Choose the folder that contains your repositories.'}
      </p>
      <p class="bg-sunken border-line m-0 rounded-md border px-3 py-2 font-mono text-xs break-all">
        ${chosen ? roots.map((root) => html`<span class="block">${root}</span>`) : 'No folder selected'}
      </p>
      ${error ? html`<p class="text-warning m-0 text-sm">${error}</p>` : null}
      <div class="flex flex-wrap justify-end gap-3">
        <button type="button" class="button" ${on('click', onChoose)}>Add folder…</button>
        <button type="button" class="button" data-variant="primary" disabled="${!chosen}" ${on('click', onScan)}>
          Scan
        </button>
      </div>
    `,
  });
};
