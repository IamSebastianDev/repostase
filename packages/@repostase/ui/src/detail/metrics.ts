import type { OverviewRepo } from '../dashboard/overview.js';
import { formatAge } from '../shared/format-age.js';
import { formatCount } from '../shared/format-count.js';
import type { RepoDetail } from './repo-detail.js';

type Metric = { readonly label: string; readonly value: string };

const sum = (values: readonly (number | null)[]) => {
  // One language without a count would make the sum a wrong number, not a smaller one.
  if (values.some((value) => value === null)) return '–';

  return formatCount(values.reduce<number>((total, value) => total + (value ?? 0), 0));
};

/** The figures about the code and about its history, as two groups. */
export const metrics = (repo: OverviewRepo, detail: RepoDetail, now: number) => {
  const code: readonly Metric[] = [
    { label: 'Lines of code', value: formatCount(repo.lines) },
    { label: 'Comment lines', value: sum(detail.languages.map((language) => language.comments)) },
    { label: 'Blank lines', value: sum(detail.languages.map((language) => language.blanks)) },
    { label: 'Code files', value: formatCount(repo.files) },
    { label: 'Lines per file', value: formatCount(Math.round(repo.lines / Math.max(repo.files, 1))) },
  ];
  const history: readonly Metric[] = [
    { label: 'Commits', value: formatCount(detail.commits) },
    { label: 'Branches', value: formatCount(detail.branches) },
    { label: 'Uncommitted files', value: formatCount(detail.uncommittedFiles) },
    { label: 'Unpushed commits', value: detail.unpushed ? 'Yes' : 'No' },
    { label: 'Last commit', value: formatAge(detail.lastCommit, now) },
    { label: 'Last activity', value: formatAge(repo.lastActivity, now) },
  ];

  return [
    { title: 'Code', entries: code },
    { title: 'Git', entries: history },
  ];
};
