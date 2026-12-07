import { Panel } from '@bytewinter/ui';
import { html, on } from '@grainular/nord';

type StartProps = {
  /** The folder to scan, `null` until one is chosen. */
  readonly root: string | null;
  readonly error: string | null;
  readonly onChoose: () => void;
  readonly onScan: () => void;
};

/** The first screen: choose a folder and scan it. */
export const Start = ({ root, error, onChoose, onScan }: StartProps) =>
  Panel({
    children: html`
      <h2 class="m-0 text-base font-semibold">${root ? 'Ready to scan' : 'Choose a folder'}</h2>
      <p class="text-muted m-0 text-sm">
        ${root ? 'This folder will be scanned.' : 'Choose the folder that contains your repositories.'}
      </p>
      <p class="bg-sunken border-line m-0 rounded-md border px-3 py-2 font-mono text-xs break-all">
        ${root ?? 'No folder selected'}
      </p>
      ${error ? html`<p class="text-warning m-0 text-sm">${error}</p>` : null}
      <div class="flex flex-wrap justify-end gap-3">
        <button type="button" class="button" ${on('click', onChoose)}>Choose folder…</button>
        <button type="button" class="button" data-variant="primary" disabled="${!root}" ${on('click', onScan)}>
          Scan
        </button>
      </div>
    `,
  });
