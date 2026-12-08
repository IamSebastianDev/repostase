import { grain } from '@grainular/grains';

/** The column the repository table is ordered by. */
export type TableSort = { readonly column: number; readonly descending: boolean };

// The dashboard is built anew after every job, so the choice lives here. It starts
// with the largest build output on top.
export const tableSort = grain<TableSort>({ column: 5, descending: true });
