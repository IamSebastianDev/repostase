import { Dashboard, DeleteReview, JobStatus, Panel, RepoDetailView, RestoreLog, SettingsForm } from '@bytewinter/ui';
import { SweepReview, SweepSummary, WindowFrame, Workspace } from '@bytewinter/ui';
import { derived } from '@grainular/grains';
import { $render, html, type ComponentFragment } from '@grainular/nord';
import { restoreJob } from './state/restore.js';
import { sweepFlow, type View } from './state/sweep.js';
import { windowControls } from './state/window.js';
import { Start } from './views/start.component.js';

const { progress, chooseFolder, review, rescan, sweep, sweepRepo, restore, stop, back } = sweepFlow;
const { openRepo, openSettings, saveSettings, addFolder, removeFolder, pin, unpin, grantAccess, reveal, edit } =
  sweepFlow;
const { reviewDelete, confirmDelete } = sweepFlow;
const actions = { onOpen: openRepo, onSweep: sweepRepo, onRestore: restore, onPin: pin, onDelete: reviewDelete };
const folderActions = { onAddFolder: addFolder, onRemoveFolder: removeFolder };
const settingsActions = { ...folderActions, onSave: saveSettings, onUnpin: unpin, onBack: back };

const dashboardActions = { onSettings: openSettings, onRescan: rescan, onReview: review, onGrantAccess: grantAccess };

type Views = { [Name in View['name']]: (view: Extract<View, { name: Name }>) => ComponentFragment };

const views: Views = {
  start: ({ roots, error }) => Start({ roots, error, onChoose: chooseFolder, onScan: rescan }),
  dashboard: ({ overview, now, error }) => Dashboard({ overview, now, error, actions, ...dashboardActions }),
  settings: ({ page, overview, error }) => {
    const form = SettingsForm({ ...page, error, ...settingsActions });
    if (!overview) return form;

    const rail = { repos: overview.repos, away: 'settings' as const, onSettings: openSettings, onBrowse: back };
    return Workspace({ ...rail, children: form });
  },
  detail: ({ overview, repo: path, detail, now }) => {
    // The detail was read from the same scan, so the repository is in its list.
    const repo = overview.repos.find((candidate) => candidate.path === path)!;
    const { roots, scannedAt } = overview;
    const opening = { onReveal: reveal, onEdit: edit };
    const page = RepoDetailView({ repo, detail, roots, scannedAt, now, actions, onBack: back, ...opening });
    const rail = { repos: overview.repos, away: 'repository' as const, onSettings: openSettings, onBrowse: back };

    return Workspace({ ...rail, children: page });
  },
  scanning: () => JobStatus({ title: 'Scanning', progress, stopLabel: 'Cancel', onStop: stop }),
  review: ({ review: dryRun, checkActive }) =>
    SweepReview({ ...dryRun, checkActive, onCancel: back, onConfirm: sweep }),
  sweeping: () => JobStatus({ title: 'Sweeping', progress, stopLabel: 'Stop after current', onStop: stop }),
  restoring: ({ repo }) => RestoreLog({ ...restoreJob, repo, onStop: stop, onDone: back }),
  done: ({ result }) => SweepSummary({ result, onDone: back }),
  delete: ({ preview }) => DeleteReview({ preview, onCancel: back, onConfirm: confirmDelete }),
  waiting: ({ title }) => Panel({ children: html`<p class="m-0">${title}…</p>` }),
};

// TypeScript cannot tell that the entry picked by name takes that very view.
const show = (view: View) => (views[view.name] as (view: View) => ComponentFragment)(view);

/** The dashboard window. */
export const App = () =>
  WindowFrame({
    title: 'Bytewinter',
    controls: windowControls,
    children: html`${$render(derived(sweepFlow.view, show))}`,
  });
