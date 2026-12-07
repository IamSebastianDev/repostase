import { Dashboard, JobStatus, SweepReview, SweepSummary, WindowFrame } from '@bytewinter/ui';
import { derived } from '@grainular/grains';
import { $render, html, type ComponentFragment } from '@grainular/nord';
import { sweepFlow, type View } from './state/sweep.js';
import { windowControls } from './state/window.js';
import { Start } from './views/start.component.js';

const { progress, chooseFolder, review, rescan, sweep, stop, back } = sweepFlow;

type Views = { [Name in View['name']]: (view: Extract<View, { name: Name }>) => ComponentFragment };

const views: Views = {
  start: ({ root, error }) => Start({ root, error, onChoose: chooseFolder, onScan: rescan }),
  dashboard: ({ overview, now, error }) =>
    Dashboard({ overview, now, error, onChoose: chooseFolder, onRescan: rescan, onReview: review }),
  scanning: () => JobStatus({ title: 'Scanning', progress, stopLabel: 'Cancel', onStop: stop }),
  review: ({ review }) => SweepReview({ ...review, onCancel: back, onConfirm: sweep }),
  sweeping: () => JobStatus({ title: 'Sweeping', progress, stopLabel: 'Stop after this repository', onStop: stop }),
  done: ({ result }) => SweepSummary({ result, onDone: back }),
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
