import tailwindcss from '@tailwindcss/vite';
import { defaultClientConditions, defineConfig } from 'vite';

export default defineConfig(({ command }) => ({
  plugins: [tailwindcss()],
  // While developing, workspace packages are read from their source (the `source`
  // condition in their exports), so editing one shows up without building it.
  resolve: {
    conditions: command === 'serve' ? ['source', ...defaultClientConditions] : [...defaultClientConditions],
  },
  // Tauri expects the dev server at exactly this address, and its own build
  // messages should stay on screen.
  server: { port: 1420, strictPort: true },
  clearScreen: false,
}));
