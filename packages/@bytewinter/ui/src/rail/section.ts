import { grain } from '@grainular/grains';
import type { RepoState } from '../dashboard/overview.js';

/** An entry of the rail that shows something of the dashboard. */
export type Section = 'overview' | 'all' | 'history' | RepoState;

// There is one rail, and the dashboard is built anew after every job, so what was
// picked lives here rather than in either of them.
/** The picked entry. */
export const section = grain<Section>('overview');
