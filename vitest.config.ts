import { defineConfig } from 'vitest/config';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { resolve } from 'node:path';

export default defineConfig({
	// Compiles runes ($state) in the *.svelte.ts stores under test.
	plugins: [svelte()],
	test: {
		environment: 'node',
		include: ['src/**/*.test.ts'],
	},
	resolve: {
		alias: {
			$lib: resolve('./src/lib'),
		},
	},
});
