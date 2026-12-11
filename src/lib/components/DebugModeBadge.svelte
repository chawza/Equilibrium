<script lang="ts">
	import { runtimeStore } from '$lib/stores/runtime.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import { NEEDS_REVIEW_BADGE } from '$lib/constants/status-badge';

	let colors = $derived(NEEDS_REVIEW_BADGE[themeStore.value === 'dark' ? 'dark' : 'light']);
</script>

{#if runtimeStore.isDebug}
	<span
		data-testid="debug-mode-badge"
		title="Debug build — database: {runtimeStore.dbPath}"
		style="
			display: inline-flex; align-items: center;
			padding: 1px 6px; border-radius: 9999px;
			font-size: 10px; font-weight: 600; line-height: 14px;
			letter-spacing: 0.04em; text-transform: uppercase;
			background: {colors.bg}; color: {colors.fg};
			cursor: default; user-select: none;
		"
	>
		debug
	</span>
{/if}
