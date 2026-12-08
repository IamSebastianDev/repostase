import type { CustomRule } from './settings.js';

// One rule per line, written as the folder and then the file next to it.
const words = (line: string) => line.split(/\s+/);
const lines = (text: string) =>
  text
    .split('\n')
    .map((line) => line.trim())
    .filter(Boolean);

// Mirrors what the core accepts, so that a typo is reported in the field and the
// text stays there to be corrected.
const isName = (name: string) => !['', '.', '..', '.git'].includes(name) && !name.includes('/');
const isRule = (line: string) => words(line).length === 2 && words(line).every(isName);

export const parseRules = (text: string): CustomRule[] =>
  lines(text).map((line) => {
    const [directory = '', marker = ''] = words(line);
    return { directory, marker };
  });

export const printRules = (rules: readonly CustomRule[]) =>
  rules.map(({ directory, marker }) => `${directory} ${marker}`).join('\n');

/** What is wrong with the text, or an empty string. */
export const checkRules = (text: string) => {
  const wrong = lines(text).find((line) => !isRule(line));

  return wrong === undefined ? '' : `"${wrong}" is not a folder name followed by a file name.`;
};
