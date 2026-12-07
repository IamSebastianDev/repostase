import { playwright } from '@vitest/browser-playwright';

/**
 * Browser tests run in headless WebKit, the engine Tauri renders with on macOS.
 * Shared so that every browser test runs the same way.
 */
export const webkit = {
  enabled: true,
  headless: true,
  screenshotFailures: false,
  provider: playwright(),
  instances: [{ browser: 'webkit' as const }],
};
