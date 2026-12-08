import { createDirective } from '@grainular/nord';

// Interpolating `checked` does not work for radio buttons: while the template is
// parsed each of them carries the attribute, the last one wins the group, and
// removing it there leaves none selected.
/** Checks the input if `checked` is true. */
export const checkedWhen = (checked: boolean) =>
  createDirective<HTMLInputElement>((input) => {
    if (checked) input.checked = true;
  });
