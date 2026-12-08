import type { Slice } from '../chart/slice.js';
import { topSlices } from '../chart/top-slices.js';
import { section } from '../rail/section.js';
import { formatBytes } from '../shared/format-bytes.js';
import { formatCount } from '../shared/format-count.js';
import { locate } from '../shared/locate.js';
import type { Overview } from './overview.js';
import { stateNames, states } from './state-names.js';
import type { summarize } from './summarize.js';

type Summary = ReturnType<typeof summarize>;

const bytes = (slice: Omit<Slice, 'display'>) => ({ ...slice, display: formatBytes(slice.value) });

const diskSlices = (summary: Summary) =>
  [
    bytes({ slot: 1, label: 'Stale output', value: summary.sweepable, onClick: () => section.set('stale') }),
    bytes({ slot: 2, label: 'Active output', value: summary.inUse, onClick: () => section.set('active') }),
    bytes({ slot: 3, label: 'Other ignored', value: summary.kept }),
    bytes({ slot: 4, label: 'Git', value: summary.git }),
    bytes({ slot: 5, label: 'Source', value: summary.source }),
  ].filter(({ value }) => value > 0);

// A state keeps its colour whether or not the others occur.
const stateSlots = { stale: 1, active: 2, swept: 3, pinned: 4 } as const;

const stateSlices = ({ repos }: Overview) =>
  states
    .map((state) => {
      const value = repos.filter((repo) => repo.state === state).length;
      const onClick = () => section.set(state);

      return { slot: stateSlots[state], label: stateNames[state], value, display: formatCount(value), onClick };
    })
    .filter(({ value }) => value > 0);

/** The overview's rings: the disk, the repositories, the build output and the code. */
export const overviewCharts = (overview: Overview, summary: Summary, onOpen: (repo: string) => void) => {
  const { repos, roots, languages } = overview;
  const outputs = repos.map((repo) => ({
    label: locate(repo.path, roots).name,
    value: repo.sizes.regenerable,
    onClick: () => onOpen(repo.path),
  }));
  const output = outputs.reduce((sum, { value }) => sum + value, 0);
  const written = languages.map(({ name, lines }) => ({ label: name, value: lines }));

  return [
    {
      part: 'disk',
      title: 'Disk space',
      total: { value: formatBytes(summary.total), label: 'on disk' },
      slices: diskSlices(summary),
    },
    {
      part: 'states',
      title: 'Repositories',
      total: { value: formatCount(repos.length), label: 'repositories' },
      slices: stateSlices(overview),
    },
    {
      part: 'output',
      title: 'Build output',
      total: { value: formatBytes(output), label: 'build output' },
      slices: topSlices(outputs, formatBytes),
    },
    {
      part: 'languages',
      title: 'Languages',
      total: { value: formatCount(summary.lines), label: 'lines of code' },
      slices: topSlices(written, formatCount),
    },
  ];
};
