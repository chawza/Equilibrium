<script lang="ts">
	import { X } from '@lucide/svelte';
	import { tagStyle } from '$lib/constants/tag-colors';
	import { themeStore } from '$lib/stores/theme.svelte';
	import type { Tag } from '$lib/types';

	interface Props {
		/** Active filter tags, in the order they were selected. */
		tags: Tag[];
		shownCount: number;
		totalCount: number;
		onremove: (tagId: number) => void;
		onclear: () => void;
	}

	let { tags, shownCount, totalCount, onremove, onclear }: Props = $props();

	let isDark = $derived(themeStore.value === 'dark');
</script>

<div
	role="region"
	aria-label="Active tag filters"
	data-e2e="budget-tag-filter-bar"
	style="
		display: flex; align-items: center; flex-wrap: wrap; gap: 4px 6px;
		min-height: 36px; margin-bottom: 12px;
		font-size: 12px; color: hsl(var(--muted-foreground));
	"
>
	<span data-e2e="budget-tag-filter-count" style="font-variant-numeric: tabular-nums; margin-right: 2px;">
		{shownCount} of {totalCount} records ·
	</span>
	{#each tags as tag (tag.id)}
		{@const cs = tagStyle(tag.color, isDark)}
		<button
			type="button"
			class="filter-tag"
			data-e2e="budget-tag-filter-pill"
			data-tag-name={tag.name}
			aria-label="Remove filter {tag.name}"
			onclick={() => onremove(tag.id)}
			style="color: {cs.text};"
		>
			<span style="width: 6px; height: 6px; border-radius: 50%; background: {cs.dot}; flex-shrink: 0;"></span>
			{tag.name}
			<span class="filter-tag-x"><X size={10} strokeWidth={2.8} /></span>
		</button>
	{/each}
	<button
		type="button"
		class="filter-clear"
		data-e2e="budget-tag-filter-clear"
		onclick={onclear}
	>
		Clear filter
	</button>
</div>

<style>
	.filter-tag {
		display: inline-flex; align-items: center; gap: 5px;
		padding: 3px 6px; border: none; border-radius: 6px;
		background: transparent; cursor: pointer; font-family: inherit;
		font-size: 12px; font-weight: 500; line-height: 18px; white-space: nowrap;
		transition: background 0.12s;
	}
	.filter-tag:hover {
		background: hsl(var(--accent));
	}
	.filter-tag-x {
		display: inline-flex; opacity: 0.4; transition: opacity 0.12s;
	}
	.filter-tag:hover .filter-tag-x {
		opacity: 1;
	}
	.filter-clear {
		margin-left: auto; padding: 4px 8px; border: none; border-radius: 6px;
		background: transparent; cursor: pointer; font-family: inherit;
		font-size: 12px; font-weight: 500; color: hsl(var(--muted-foreground));
		transition: background 0.12s, color 0.12s;
	}
	.filter-clear:hover {
		background: hsl(var(--accent)); color: hsl(var(--foreground));
	}
</style>
