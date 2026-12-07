import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import type { Settings } from '../../src/settings/settings.js';
import { SettingsForm } from '../../src/settings/settings-form.component.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};
const current: Settings = { staleAfterDays: 90, scanEveryHours: 24, mode: 'review', paused: false };

// Saving resolves a real promise, so a test can read what would be stored.
const show = (settings = current) => {
  const { promise: saved, resolve } = Promise.withResolvers<Settings>();
  const props = { settings, roots: ['/code'], pins: [], error: null, onSave: resolve };
  mount(() => SettingsForm({ ...props, onChoose: nothing, onUnpin: nothing, onBack: nothing }), { to: document.body });

  return saved;
};

const field = (selector: string) => document.querySelector<HTMLInputElement>(selector)!;
const save = () => document.querySelector<HTMLButtonElement>('[type="submit"]')!.click();

const choices: readonly Settings[] = [
  current,
  { staleAfterDays: 30, scanEveryHours: 6, mode: 'automatic', paused: true },
];

test.each(choices)('saving without a change keeps every setting as it was', async (settings) => {
  const saved = show(settings);

  save();

  expect(await Promise.race([saved, new Promise((done) => requestAnimationFrame(done))])).toEqual(settings);
});

test('what the user changes is what gets saved', async () => {
  const saved = show();

  field('[name="staleAfterDays"]').value = '45';
  field('[value="automatic"]').click();
  save();

  expect(await saved).toEqual({ ...current, staleAfterDays: 45, mode: 'automatic' });
});
