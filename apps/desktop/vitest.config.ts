import { webkit } from '@repository/configs/vitest.webkit.ts';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  // As the app is built, so that tests see components as the window would.
  plugins: [tailwindcss()],
  test: { include: ['tests/**/*.test.ts'], passWithNoTests: true, browser: webkit },
});
