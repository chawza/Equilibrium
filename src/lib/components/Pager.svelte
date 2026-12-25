<script lang="ts">
	import { ChevronLeft, ChevronRight } from '@lucide/svelte';

	let {
		page,
		pageCount,
		pageSize,
		total,
		noun,
		onchange,
	}: {
		page: number;
		pageCount: number;
		pageSize: number;
		total: number;
		noun: string;
		onchange: (page: number) => void;
	} = $props();

	const firstShown = $derived((page - 1) * pageSize + 1);
	const lastShown = $derived(Math.min(page * pageSize, total));
</script>

{#snippet stepButton(label: string, targetPage: number, Icon: typeof ChevronLeft)}
	{@const disabled = targetPage < 1 || targetPage > pageCount}
	<button
		type="button"
		aria-label={label}
		{disabled}
		onclick={() => onchange(targetPage)}
		style="
			width: 30px; height: 30px; border-radius: 6px;
			display: inline-flex; align-items: center; justify-content: center;
			border: 1px solid hsl(var(--border));
			background: hsl(var(--background)); color: hsl(var(--foreground));
			cursor: {disabled ? 'default' : 'pointer'}; opacity: {disabled ? 0.4 : 1};
		"
	>
		<Icon size={14} />
	</button>
{/snippet}

<nav
	aria-label="Pages"
	style="
		display: flex; align-items: center; justify-content: space-between;
		margin-top: 16px; font-variant-numeric: tabular-nums;
	"
>
	<span class="text-caption">{firstShown}–{lastShown} of {total} {noun}</span>
	<div style="display: flex; align-items: center; gap: 10px;">
		{@render stepButton('Previous page', page - 1, ChevronLeft)}
		<span class="text-caption" style="color: hsl(var(--foreground));">Page {page} of {pageCount}</span>
		{@render stepButton('Next page', page + 1, ChevronRight)}
	</div>
</nav>
