import type { Sizes } from './overview.js';

/** The four parts of the disk usage, in the order and colour they are shown in. */
export const sizeParts: readonly { readonly key: keyof Sizes; readonly label: string; readonly color: string }[] = [
  { key: 'source', label: 'Source (tracked)', color: 'bg-source' },
  { key: 'git', label: '.git history', color: 'bg-muted' },
  { key: 'other', label: 'Other (kept)', color: 'bg-warning' },
  { key: 'regenerable', label: 'Regenerable (target, node_modules…)', color: 'bg-accent' },
];
