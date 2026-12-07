import { webkit } from '@repository/configs/vitest.webkit.ts';
import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [tailwindcss()],
  test: { include: ['tests/**/*.test.ts'], browser: webkit },
});
