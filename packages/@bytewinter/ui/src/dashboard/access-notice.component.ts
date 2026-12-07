import { html, on } from '@grainular/nord';

type AccessNoticeProps = {
  /** Folders the scan was not allowed to read. */
  readonly folders: readonly string[];
  readonly onGrant: () => void;
};

/** Says which folders were left out for lack of permission, and where to grant it. */
export const AccessNotice = ({ folders, onGrant }: AccessNoticeProps) => html`
  <div class="card flex flex-wrap items-start gap-3" data-part="access">
    <details class="min-w-0 flex-1 text-sm">
      <summary>${folders.length} ${folders.length === 1 ? 'folder' : 'folders'} could not be read</summary>
      <p class="text-muted mt-2 mb-1">
        Repositories inside are missing. For protected folders, turn on Full Disk Access for Bytewinter and rescan.
      </p>
      ${folders.map((folder) => html`<div class="text-muted font-mono text-xs break-all">${folder}</div>`)}
    </details>
    <button type="button" class="button" data-part="grant" ${on('click', onGrant)}>Open System Settings</button>
  </div>
`;
