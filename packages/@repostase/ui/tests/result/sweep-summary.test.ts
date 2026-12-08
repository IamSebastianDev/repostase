import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { SweepSummary } from '../../src/result/sweep-summary.component.js';

afterEach(() => document.body.replaceChildren());

test('a partly deleted folder is told apart from an untouched one, and its space counted', () => {
  const result = {
    removed: [{ repo: '/code/atlas', path: 'target', bytes: 3_000_000_000 }],
    refused: [
      { path: '/code/beacon/dist', reason: 'Permission denied', freed: 500_000_000 },
      { path: '/code/cedar', reason: 'pinned since the review', freed: 0 },
    ],
  };

  mount(() => SweepSummary({ result, onDone: () => {} }), { to: document.body });
  const text = document.body.textContent.replace(/\s+/g, ' ');

  expect(text).toContain('3.5 GB freed');
  expect(text).toContain('Partly deleted: /code/beacon/dist (Permission denied)');
  expect(text).toContain('Not removed: /code/cedar (pinned since the review)');
});
