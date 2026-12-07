import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import type { KeptFolder, SkippedRepo, SweepPlan } from './sweep-plan.js';

const work: Record<KeptFolder['artifact']['work'], string> = {
  uncommitted: 'uncommitted files',
  stash: 'stashed changes',
  unpushed: 'unpushed commits',
  unreadable: 'an unreadable repository',
};

const reasons: readonly SkippedRepo['reason'][] = ['pinned', 'active', 'building'];

/** Counts the skipped repositories per reason, such as "2 pinned, 5 active". */
const summarize = (skipped: readonly SkippedRepo[]) =>
  reasons
    .map((reason) => [skipped.filter((repo) => repo.reason === reason).length, reason] as const)
    .filter(([count]) => count > 0)
    .map(([count, reason]) => `${count} ${reason}`)
    .join(', ');

type LeftAloneProps = Pick<SweepPlan, 'kept' | 'skipped'> & { readonly failures: number };

// Skipped repositories are only counted. Kept folders are named one by one,
// because the user can act on each of them by pushing or discarding the work.
/** What the sweep will not touch, and why. */
export const LeftAlone = ({ kept, skipped, failures }: LeftAloneProps) => html`
  <div class="text-muted grid gap-2 py-3 text-sm">
    ${kept.map(
      ({ repo, artifact }) =>
        html`<div data-part="kept">
          Kept <span class="font-mono">${repo}/${artifact.path}/</span> (${formatBytes(artifact.bytes)}):
          ${work[artifact.work]} in <span class="font-mono">${artifact.repository}</span>
        </div>`,
    )}
    ${skipped.length > 0 ? html`<div data-part="skipped">Skipped: ${summarize(skipped)}</div>` : null}
    ${failures > 0 ? html`<div data-part="failures">Could not be scanned: ${failures}</div>` : null}
  </div>
`;
