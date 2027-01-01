import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [svelte()],
  build: { target: 'edge120', assetsInlineLimit: 0, chunkSizeWarningLimit: 700 },
  // Lu par theme.test.ts ; sans cela, Vitest remplace tout fichier CSS par du vide.
  test: { css: true },
});
