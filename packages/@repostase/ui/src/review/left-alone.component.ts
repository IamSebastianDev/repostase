import { html } from '@grainular/nord';
import { formatBytes } from '../shared/format-bytes.js';
import type { KeptReason, SkippedRepo, SweepPlan } from './sweep-plan.js';

type LocalWork = Extract<KeptReason, { kind: 'localWork' }>['work'];

const work: Record<LocalWork, string> = {
  uncommitted: 'uncommitted files',
  stash: 'stashed changes',
  unpushed: 'unpushed commits',
  unreadable: 'an unreadable repository',
};

const explain = (reason: KeptReason) =>
  reason.kind === 'localWork'
    ? html`${work[reason.work]} in <span class="font-mono">${reason.repository}</span>`
    : html`no permission to remove <span class="font-mono">${reason.path}</span>`;

const reasons: readonly SkippedRepo['reason'][] = ['pinned', 'building'];

/** Counts the skipped repositories per reason, such as "2 pinned, 1 building". */
const summarize = (skipped: readonly SkippedRepo[]) =>
  reasons
    .map((reason) => [skipped.filter((repo) => repo.reason === reason).length, reason] as const)
    .filter(([count]) => count > 0)
    .map(([count, reason]) => `${count} ${reason}`)
    .join(', ');

type LeftAloneProps = Pick<SweepPlan, 'kept' | 'skipped'> & { readonly failures: number };

// Skipped repositories are only counted. Kept folders are named one by one,
// because the user can act on each of them: push the work or fix the permissions.
/** What the sweep will not touch, and why. */
export const LeftAlone = ({ kept, skipped, failures }: LeftAloneProps) => html`
  <div class="text-muted grid gap-2 py-3 text-sm">
    ${kept.map(
      ({ repo, artifact }) =>
        html`<div data-part="kept">
          Kept <span class="font-mono">${repo}/${artifact.path}/</span> (${formatBytes(artifact.bytes)}):
          ${explain(artifact.reason)}
        </div>`,
    )}
    ${skipped.length > 0 ? html`<div data-part="skipped">Skipped: ${summarize(skipped)}</div>` : null}
    ${failures > 0 ? html`<div data-part="failures">Could not be scanned: ${failures}</div>` : null}
  </div>
`;
