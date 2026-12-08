import { createDirective } from '@grainular/nord';
import { checkRules } from './custom-rules.js';

// A `textarea` takes its content as raw text, so the value is set from here.
/** Fills the field and lets the browser refuse to submit a malformed rule. */
export const rulesField = (initial: string) =>
  createDirective<HTMLTextAreaElement>((field) => {
    const check = () => field.setCustomValidity(checkRules(field.value));

    field.value = initial;
    check();
    field.addEventListener('input', check);
    return () => field.removeEventListener('input', check);
  });
