import { mount } from '@grainular/nord';
import { afterEach, expect, test } from 'vitest';
import type { Settings } from '../../src/settings/settings.js';
import { SettingsForm } from '../../src/settings/settings-form.component.js';

afterEach(() => document.body.replaceChildren());

const nothing = () => {};
const current: Settings = {
  staleAfterDays: 90,
  scanEveryHours: 24,
  mode: 'review',
  paused: false,
  rules: { toggled: {}, custom: [] },
  editor: '',
  theme: 'frost',
};

// Saving resolves a real promise, so a test can read what would be stored.
const ecosystems = [
  { name: 'Rust', markers: ['Cargo.toml'], directories: ['target'], enabled: true },
  { name: 'dist', markers: ['package.json'], directories: ['dist'], enabled: false },
];
const show = (settings = current, autostart = false) => {
  const { promise: saved, resolve } = Promise.withResolvers<{ settings: Settings; autostart: boolean }>();
  const onSave = (chosen: Settings, startAtLogin: boolean) => resolve({ settings: chosen, autostart: startAtLogin });
  const enabled = ecosystems.map((choice) => ({
    ...choice,
    enabled: settings.rules.toggled[choice.name] ?? choice.enabled,
  }));
  const props = { settings, ecosystems: enabled, autostart, roots: ['/code'], pins: [], error: null, onSave };
  mount(
    () => SettingsForm({ ...props, onAddFolder: nothing, onRemoveFolder: nothing, onUnpin: nothing, onBack: nothing }),
    { to: document.body },
  );

  return saved;
};

const field = (selector: string) => document.querySelector<HTMLInputElement>(selector)!;
const save = () => document.querySelector<HTMLButtonElement>('[type="submit"]')!.click();

const chosenRules = { toggled: { dist: true }, custom: [{ directory: '_build', marker: 'mix.exs' }] };
const choices: readonly { settings: Settings; autostart: boolean }[] = [
  { settings: current, autostart: false },
  {
    settings: {
      staleAfterDays: 30,
      scanEveryHours: 6,
      mode: 'automatic',
      paused: true,
      rules: chosenRules,
      editor: 'Zed',
      theme: 'ember',
    },
    autostart: true,
  },
];

test.each(choices)('saving without a change keeps every setting as it was', async (choice) => {
  const saved = show(choice.settings, choice.autostart);

  save();

  expect(await Promise.race([saved, new Promise((done) => requestAnimationFrame(done))])).toEqual(choice);
});

test('what the user changes is what gets saved', async () => {
  const saved = show();

  field('[name="staleAfterDays"]').value = '45';
  field('[value="automatic"]').click();
  field('[value="ember"]').click();
  save();

  expect((await saved).settings).toEqual({ ...current, staleAfterDays: 45, mode: 'automatic', theme: 'ember' });
});

test('toolchains and custom folders can be changed', async () => {
  const saved = show();

  field('[value="dist"]').click();
  field('[name="custom"]').value = '_build mix.exs';
  field('[name="custom"]').dispatchEvent(new Event('input'));
  save();

  expect((await saved).settings.rules).toEqual(chosenRules);
});

test('a custom folder given as a path is not saved', () => {
  show();

  field('[name="custom"]').value = '../elsewhere mix.exs';
  field('[name="custom"]').dispatchEvent(new Event('input'));

  expect(field('.settings-form').checkValidity()).toBe(false);
});
