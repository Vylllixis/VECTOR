import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  build: { target: 'edge120', assetsInlineLimit: 0, chunkSizeWarningLimit: 700 },
});
