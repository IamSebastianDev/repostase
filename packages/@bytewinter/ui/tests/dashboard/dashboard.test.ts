import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import { Dashboard } from '../../src/dashboard/dashboard.component.js';
import { overview } from '../fixtures/overview.js';

afterEach(() => document.body.replaceChildren());

const show = () => {
  const nothing = () => {};
  const props = { overview, now: overview.scannedAt, error: null, onChoose: nothing, onRescan: nothing };
  mount(() => Dashboard({ ...props, onReview: nothing }), { to: document.body });
};

const text = (selector: string) => document.querySelector(selector)!.textContent.replace(/\s+/g, ' ').trim();

test('the sweep button counts only the build output of stale repositories', () => {
  show();

  expect(text('[data-part="review"]')).toBe('Review sweep · 3.0 GB');
});

test('every repository is listed with its sizes and where it stands', () => {
  show();

  expect(text('[data-repo="/code/atlas"]')).toContain('3.0 GB');
  expect(text('[data-repo="/code/atlas"]')).toContain('Stale');
  expect(text('[data-repo="/code/current"]')).toContain('Active');
  expect(text('[data-repo="/code/ember"]')).toContain('Swept');
});
