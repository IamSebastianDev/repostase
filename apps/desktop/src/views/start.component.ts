import { Panel } from '@bytewinter/ui';
import { html, on } from '@grainular/nord';

type StartProps = {
  /** The folder to scan, `null` until one is chosen. */
  readonly root: string | null;
  readonly error: string | null;
  readonly onChoose: () => void;
  readonly onScan: () => void;
};

/** Where a sweep begins: the folder to look through. */
export const Start = ({ root, error, onChoose, onScan }: StartProps) =>
  Panel({
    children: html`
      <h2 class="m-0 text-base font-semibold">${root ? 'Ready to scan' : 'Choose a folder'}</h2>
      <p class="text-muted m-0 text-sm">
        ${root ? 'Repositories are looked for in this folder.' : 'Pick where your repositories are.'}
      </p>
      <p class="bg-sunken border-line m-0 rounded-md border px-3 py-2 font-mono text-xs break-all">
        ${root ?? 'No folder yet'}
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
