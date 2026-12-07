import { grain } from '@grainular/grains';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

// A long build prints more than anyone reads, so only the tail is kept.
const kept = 500;

const lines = grain<readonly string[]>([]);
const seconds = grain(0);
const ending = grain<string | null>(null);

void listen<string>('output', ({ payload }) => lines.update((current) => [...current, payload].slice(-kept)));

const run = async (repo: string) => {
  lines.set([]);
  seconds.set(0);
  ending.set(null);

  const started = Date.now();
  const clock = setInterval(() => seconds.set(Math.floor((Date.now() - started) / 1000)), 1000);

  // A failure is shown under the output that explains it, so it stays here.
  const message = await invoke<boolean>('restore', { repo }).then(
    (restored) => (restored ? 'Restored.' : 'Cancelled.'),
    (error: unknown) => String(error),
  );

  clearInterval(clock);
  ending.set(message);
};

/** The rebuild of one repository. */
export const restoreJob = { lines, seconds, ending, run };
