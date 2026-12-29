import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { svelteTesting } from '@testing-library/svelte/vite';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));

export default defineConfig({
  plugins: [tailwindcss(), svelte(), process.env.VITEST ? svelteTesting() : null],
  clearScreen: false,
  resolve: { alias: { $lib: root + 'src/lib', $content: root + 'content', $catalog: root + 'catalog' } },
  server: { port: 1420, strictPort: true, fs: { allow: [root] } },
  envPrefix: ['VITE_', 'TAURI_ENV_'],
  build: {
    target: 'es2022',
    chunkSizeWarningLimit: 1500,
    sourcemap: false
  },
  test: {
    environment: 'jsdom',
    include: ['tests/**/*.test.ts'],
    setupFiles: ['tests/setup.ts']
  }
});
