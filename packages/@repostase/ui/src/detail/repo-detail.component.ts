import { html, on } from '@grainular/nord';
import type { OverviewRepo } from '../dashboard/overview.js';
import { RowAction } from '../dashboard/row-action.component.js';
import type { RowActions } from '../dashboard/row-actions.js';
import { stateNames } from '../dashboard/state-names.js';
import { formatSince } from '../shared/format-since.js';
import { locate } from '../shared/locate.js';
import { DiskUsage } from './disk-usage.component.js';
import { LanguageTable } from './language-table.component.js';
import { metrics } from './metrics.js';
import type { RepoDetail } from './repo-detail.js';
import '../shared/button.css';
import './repo-detail.component.css';

type RepoDetailViewProps = {
  readonly repo: OverviewRepo;
  readonly detail: RepoDetail;
  readonly roots: readonly string[];
  /** When the figures were gathered. */
  readonly scannedAt: number;
  readonly now: number;
  readonly actions: RowActions;
  readonly onBack: () => void;
  readonly onReveal: (repo: string) => void;
  readonly onEdit: (repo: string) => void;
};

/** Everything known about one repository. */
export const RepoDetailView = (props: RepoDetailViewProps) => {
  const { repo, detail, roots, scannedAt, now, actions, onBack, onReveal, onEdit } = props;

  return html`
    <div class="repo-detail">
      <header>
        <button type="button" class="button" data-part="back" ${on('click', onBack)}>‹ Back</button>
        <div class="min-w-0 flex-1">
          <h2 class="m-0 truncate text-base font-semibold">${locate(repo.path, roots).name}</h2>
          <div class="text-muted truncate text-xs">
            <span data-part="state">${stateNames[repo.state]}</span> · <span class="font-mono">${repo.path}</span> ·
            scanned ${formatSince(scannedAt, now)}
          </div>
        </div>
        <button type="button" class="button" data-part="reveal" ${on('click', () => onReveal(repo.path))}>
          Show in Finder
        </button>
        <button type="button" class="button" data-part="edit" ${on('click', () => onEdit(repo.path))}>
          Open in editor
        </button>
        ${RowAction({ repo, actions })}
      </header>

      <div class="min-h-0 flex-1 overflow-auto overscroll-none">
        ${metrics(repo, detail, now).map(
          ({ title, entries }) =>
            html`<section class="metrics">
              <h3>${title}</h3>
              <dl>
                ${entries.map(
                  ({ label, value }) =>
                    html`<div data-metric="${label}">
                      <dt>${label}</dt>
                      <dd>${value}</dd>
                    </div>`,
                )}
              </dl>
            </section>`,
        )}

        <div class="flex flex-wrap items-start gap-6 p-4">
          <section class="flex min-w-0 grow-3 basis-lg flex-col gap-2">
            <h3>Languages</h3>
            ${
              detail.languages.length > 0
                ? LanguageTable(detail.languages)
                : html`<p class="text-muted m-0">No code found.</p>`
            }
          </section>
          <div class="flex min-w-0 grow basis-64 flex-col gap-5">${DiskUsage(repo, detail.artifacts)}</div>
        </div>
      </div>
    </div>
  `;
};
