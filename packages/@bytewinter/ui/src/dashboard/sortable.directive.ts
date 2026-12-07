import { createDirective } from '@grainular/nord';
import { tableSort, type TableSort } from './table-sort.js';

const valueOf = (row: HTMLTableRowElement, column: number) => row.cells[column]!.dataset['value'] ?? '';

// `numeric` compares runs of digits as numbers, so one rule serves text and sizes.
const collator = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });

const compare = ({ column, descending }: TableSort) => {
  const direction = descending ? -1 : 1;

  return (a: HTMLTableRowElement, b: HTMLTableRowElement) =>
    direction * collator.compare(valueOf(a, column), valueOf(b, column));
};

// The browser has no sorting of its own, so this adds it to a plain table: a
// header with a `data-order` button orders the rows by their cells' `data-value`.
/** Lets the headers of a table sort its rows. */
export const sortable = createDirective<HTMLTableElement>((table) => {
  const headers = [...table.tHead!.rows[0]!.cells];
  let rows: HTMLTableRowElement[] = [];

  const apply = (sort: TableSort) => {
    // Sorting always starts from the order the rows came in, which settles ties.
    if (rows.length === 0) rows = [...table.tBodies[0]!.rows];
    table.tBodies[0]!.append(...rows.toSorted(compare(sort)));

    for (const [column, header] of headers.entries()) {
      const direction = sort.descending ? 'down' : 'up';
      if (column === sort.column) header.dataset['sorted'] = direction;
      else delete header.dataset['sorted'];
    }
  };

  // A second click turns the order around. Numbers start with the largest.
  const click = ({ target }: Event) => {
    const button = (target as Element).closest<HTMLElement>('[data-order]');
    if (!button) return;

    const column = (button.parentElement as HTMLTableCellElement).cellIndex;
    const descending = button.dataset['order'] === 'number';
    tableSort.update((sort) => ({ column, descending: sort.column === column ? !sort.descending : descending }));
  };

  table.addEventListener('click', click);
  const unsubscribe = tableSort.subscribe(apply);
  // The rows are filled in after the table itself.
  queueMicrotask(() => apply(tableSort()));

  return () => {
    unsubscribe();
    table.removeEventListener('click', click);
  };
});
