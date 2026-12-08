import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import type { RepoDetail } from '../../src/detail/repo-detail.js';
import { RepoDetailView } from '../../src/detail/repo-detail.component.js';
import { overview } from '../fixtures/overview.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};
const actions = { onOpen: nothing, onSweep: nothing, onRestore: nothing, onPin: nothing, onDelete: nothing };
const rust = { name: 'Rust', files: 30, lines: 900, comments: 120, blanks: 80 };
const toml = { name: 'TOML', files: 10, lines: 300, comments: 5, blanks: 20 };
const detail: RepoDetail = {
  lastCommit: overview.scannedAt,
  commits: 42,
  branches: 3,
  uncommittedFiles: 2,
  unpushed: true,
  languages: [rust, toml],
  artifacts: [{ path: 'target', ecosystem: 'Rust', bytes: 3_000_000_000 }],
};

const show = (shown = detail) => {
  const [repo] = overview.repos;
  const { roots, scannedAt } = overview;
  const props = {
    repo: repo!,
    detail: shown,
    roots,
    scannedAt,
    now: scannedAt,
    actions,
    onBack: nothing,
    onReveal: nothing,
    onEdit: nothing,
  };
  mount(() => RepoDetailView(props), { to: document.body });
};

const text = (selector: string) => document.querySelector(selector)!.textContent.replace(/\s+/g, ' ').trim();

test('the lines are added up by kind and split by language', () => {
  show();

  expect(text('[data-metric="Comment lines"]')).toBe('Comment lines 125');
  expect(text('[data-metric="Blank lines"]')).toBe('Blank lines 100');
  expect(text('[data-language="Rust"]')).toBe('Rust 30 900 120 80 75.0%');
});

test('lines that were never counted are not shown as none', () => {
  show({ ...detail, languages: [rust, { ...toml, comments: null, blanks: null }] });

  expect(text('[data-metric="Comment lines"]')).toBe('Comment lines –');
});
