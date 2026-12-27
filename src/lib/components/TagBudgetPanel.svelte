<script lang="ts">
	import { X } from '@lucide/svelte';
	import TagBadge from '$lib/components/TagBadge.svelte';
	import { dateFormatStore } from '$lib/stores/dateformat.svelte';
	import { formatCurrency, formatDate } from '$lib/utils/format';
	import { average, countOf } from '$lib/utils/stats-scope';
	import type { TagBudgetStat } from '$lib/bindings';
	import type { BudgetSummary, Tag } from '$lib/types';

	interface Props {
		tag: Tag;
		/** Budgets the page covers, newest first. */
		budgets: BudgetSummary[];
		stats: TagBudgetStat[];
		onclose: () => void;
	}

	let { tag, budgets, stats, onclose }: Props = $props();

	const rows = $derived(
		budgets.flatMap((budget) => {
			const stat = stats.find((candidate) => candidate.budgetId === budget.id);
			return stat ? [{ budget, ...stat, total: stat.inflow + stat.outflow }] : [];
		})
	);
	const total = $derived(rows.reduce((sum, row) => sum + row.total, 0));
	const highest = $derived(Math.max(1, ...rows.map((row) => row.total)));
	const unusedCount = $derived(budgets.length - rows.length);
	const totalColor = $derived.by(() => {
		const hasInflow = rows.some((row) => row.inflow > 0);
		const hasOutflow = rows.some((row) => row.outflow > 0);
		if (hasInflow && hasOutflow) return 'hsl(var(--foreground))';
		return hasInflow ? 'hsl(var(--inflow))' : 'hsl(var(--outflow))';
	});

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape' && !e.defaultPrevented) onclose();
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<aside class="panel" aria-label="{tag.name} by budget" data-e2e="tag-budget-panel">
	<div style="padding: 24px 20px 16px; border-bottom: 1px solid hsl(var(--border));">
		<div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 14px;">
			<TagBadge {tag} />
			<button type="button" class="close" aria-label="Close panel" onclick={onclose}>
				<X size={15} />
			</button>
		</div>
		<div
			data-e2e="tag-budget-panel-total"
			style="
				font-size: 19px; font-weight: 600; letter-spacing: -0.02em;
				font-variant-numeric: tabular-nums; color: {totalColor};
			"
		>
			{formatCurrency(total)}
		</div>
		<div class="text-caption" style="margin-top: 2px; font-variant-numeric: tabular-nums;">
			{formatCurrency(average(total, rows.length))} average over {countOf(rows.length, 'budget')}
		</div>
	</div>

	<div style="flex: 1; min-height: 0; overflow-y: auto; padding: 8px 10px 20px;">
		{#each rows as row (row.budget.id)}
			<a class="row" href="/budget/{row.budget.id}">
				<span style="display: flex; align-items: baseline; justify-content: space-between; gap: 10px;">
					<span
						style="
							font-size: 13px; font-weight: 500; min-width: 0;
							overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
						"
					>{row.budget.name}</span>
					<span class="text-amount" style="font-size: 13px; flex-shrink: 0;">{formatCurrency(row.total)}</span>
				</span>
				<span class="text-caption" style="display: block; line-height: 16px;">
					{formatDate(row.budget.startDate, dateFormatStore.value)} – {formatDate(row.budget.endDate, dateFormatStore.value)}
				</span>
				<span class="track">
					<span style="width: {(row.outflow / highest) * 100}%; background: hsl(var(--outflow));"></span>
					<span style="width: {(row.inflow / highest) * 100}%; background: hsl(var(--inflow));"></span>
				</span>
			</a>
		{/each}
		{#if unusedCount > 0}
			<div class="text-caption" style="padding: 10px;">
				Not used in {countOf(unusedCount, 'other budget')}.
			</div>
		{/if}
	</div>
</aside>

<style>
	/* Below 1200px the panel slides over the page. From there on the page makes room for it. */
	.panel {
		position: fixed;
		top: 0;
		right: 0;
		bottom: 0;
		z-index: 40;
		width: 360px;
		display: flex;
		flex-direction: column;
		border-left: 1px solid hsl(var(--border));
		background: hsl(var(--card));
		box-shadow: -12px 0 32px rgba(0, 0, 0, 0.14);
		animation: slide-in 160ms ease-out;
	}
	@media (min-width: 1200px) {
		.panel {
			box-shadow: none;
			animation: none;
		}
		:global(main:has(> .panel)) {
			margin-right: 360px;
		}
	}
	@media (prefers-reduced-motion: reduce) {
		.panel {
			animation: none;
		}
	}
	@keyframes slide-in {
		from {
			transform: translateX(100%);
		}
	}
	.close {
		width: 28px;
		height: 28px;
		display: flex;
		align-items: center;
		justify-content: center;
		border: none;
		border-radius: 6px;
		background: transparent;
		color: hsl(var(--muted-foreground));
		cursor: pointer;
	}
	.close:hover {
		background: hsl(var(--accent));
		color: hsl(var(--foreground));
	}
	.row {
		display: block;
		padding: 9px 10px;
		border-radius: 6px;
		color: inherit;
		text-decoration: none;
	}
	.row:hover {
		background: hsl(var(--accent) / 0.6);
	}
	.track {
		display: flex;
		height: 4px;
		margin-top: 6px;
		border-radius: 9999px;
		background: hsl(var(--secondary));
		overflow: hidden;
	}
</style>
