import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [tailwindcss()],
  // Tauri expects the dev server at exactly this address, and its own build
  // messages should stay on screen.
  server: { port: 1420, strictPort: true },
  clearScreen: false,
});
