<script lang="ts">
	import { onMount } from 'svelte';
	import CheckMark from '$lib/components/CheckMark.svelte';
	import { dateFormatStore } from '$lib/stores/dateformat.svelte';
	import { formatDate } from '$lib/utils/format';
	import {
		BUDGET_RANGES, budgetsInScope, countOf, newestFirst,
		type BudgetRange, type BudgetScope,
	} from '$lib/utils/stats-scope';
	import type { BudgetSummary } from '$lib/types';

	interface Props {
		budgets: BudgetSummary[];
		scope: BudgetScope;
		onchange: (scope: BudgetScope) => void;
	}

	let { budgets, scope, onchange }: Props = $props();

	let open = $state(false);
	let query = $state('');
	let pickerEl = $state<HTMLDivElement | undefined>(undefined);
	let searchEl = $state<HTMLInputElement | undefined>(undefined);

	const choices = $derived(
		newestFirst(budgets).map((budget) => ({
			budget,
			dates: `${formatDate(budget.startDate, dateFormatStore.value)} – ${formatDate(budget.endDate, dateFormatStore.value)}`,
		}))
	);
	const found = $derived(
		choices.filter(({ budget, dates }) =>
			`${budget.name} ${dates}`.toLowerCase().includes(query.trim().toLowerCase())
		)
	);
	const chosenCount = $derived(budgetsInScope(budgets, { ...scope, range: 'chosen' }).length);

	function pickRange(range: BudgetRange) {
		if (range !== 'chosen') {
			open = false;
			onchange({ ...scope, range });
			return;
		}
		open = scope.range === 'chosen' ? !open : true;
		query = '';
		if (scope.range === 'chosen') return;
		// First time: start from the budgets already on screen instead of an empty page.
		const chosenIds =
			chosenCount > 0 ? scope.chosenIds : budgetsInScope(budgets, scope).map((budget) => budget.id);
		onchange({ ...scope, range, chosenIds });
	}

	function toggleBudget(id: number) {
		const chosenIds = scope.chosenIds.includes(id)
			? scope.chosenIds.filter((chosenId) => chosenId !== id)
			: [...scope.chosenIds, id];
		onchange({ ...scope, chosenIds });
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key !== 'Escape' || !open) return;
		e.preventDefault();
		open = false;
	}

	function handleOutsideClick(e: MouseEvent) {
		if (pickerEl && !pickerEl.contains(e.target as Node)) open = false;
	}

	onMount(() => {
		document.addEventListener('mousedown', handleOutsideClick);
		return () => document.removeEventListener('mousedown', handleOutsideClick);
	});

	$effect(() => {
		if (open) searchEl?.focus();
	});
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
	onkeydown={handleKeydown}
	style="flex: 1; display: flex; align-items: center; justify-content: space-between; gap: 12px; flex-wrap: wrap;"
>
	<div bind:this={pickerEl} style="position: relative; display: inline-flex;">
		<div
			role="group"
			aria-label="Budgets"
			style="display: inline-flex; background: hsl(var(--secondary)); border-radius: 8px; padding: 3px; gap: 2px;"
		>
			{#each BUDGET_RANGES as { key, label }}
				{@const active = scope.range === key}
				<button
					type="button"
					aria-pressed={active}
					aria-expanded={key === 'chosen' ? open : undefined}
					data-range={key}
					onclick={() => pickRange(key)}
					style="
						border: none; cursor: pointer; font-family: inherit; font-weight: 500; font-size: 13px;
						padding: 4px 13px; border-radius: 6px; white-space: nowrap;
						transition: background 0.12s, color 0.12s, box-shadow 0.12s;
						background: {active ? 'hsl(var(--background))' : 'transparent'};
						color: {active ? 'hsl(var(--foreground))' : 'hsl(var(--muted-foreground))'};
						box-shadow: {active ? '0 1px 2px hsl(var(--foreground) / 0.08)' : 'none'};
					"
				>
					{label}
				</button>
			{/each}
		</div>

		{#if open}
			<div
				role="group"
				aria-label="Choose budgets"
				style="
					position: absolute; top: calc(100% + 6px); left: 0; z-index: 50; width: 360px;
					background: hsl(var(--popover)); border: 1px solid hsl(var(--border));
					border-radius: var(--radius); box-shadow: 0 4px 16px rgba(0,0,0,0.12); overflow: hidden;
				"
			>
				<div style="padding: 10px 10px 8px; border-bottom: 1px solid hsl(var(--border));">
					<input
						bind:this={searchEl}
						bind:value={query}
						type="search"
						aria-label="Search budgets"
						placeholder="Search name or date…"
						style="
							width: 100%; height: 32px; padding: 0 10px; font-size: 13px; font-family: inherit;
							border: 1px solid hsl(var(--input)); border-radius: 6px;
							background: hsl(var(--background)); color: hsl(var(--foreground));
						"
					/>
				</div>
				<div style="max-height: 300px; overflow-y: auto; padding: 4px 0;">
					{#each found as { budget, dates } (budget.id)}
						{@const chosen = scope.chosenIds.includes(budget.id)}
						<button
							type="button"
							role="checkbox"
							aria-checked={chosen}
							class="choice"
							onclick={() => toggleBudget(budget.id)}
						>
							<CheckMark checked={chosen} />
							<span style="flex: 1; min-width: 0;">
								<span
									style="
										display: block; font-size: 13px; font-weight: 500; line-height: 18px;
										overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
									"
								>{budget.name}</span>
								<span class="text-caption" style="display: block; line-height: 16px;">{dates}</span>
							</span>
							<span class="text-caption" style="text-transform: capitalize;">{budget.status}</span>
						</button>
					{:else}
						<div class="text-caption" style="padding: 18px 12px; text-align: center;">
							No budget matches your search.
						</div>
					{/each}
				</div>
				<div
					style="
						display: flex; align-items: center; justify-content: space-between;
						padding: 8px 12px; border-top: 1px solid hsl(var(--border));
					"
				>
					<span class="text-caption">{countOf(chosenCount, 'budget')} chosen</span>
					<button
						type="button"
						onclick={() => (open = false)}
						style="
							font-size: 13px; font-weight: 500; padding: 4px 12px; border-radius: 6px; border: none;
							background: hsl(var(--primary)); color: hsl(var(--primary-foreground));
							cursor: pointer; font-family: inherit;
						"
					>
						Done
					</button>
				</div>
			</div>
		{/if}
	</div>

	{#if scope.range !== 'chosen'}
		<button
			type="button"
			role="checkbox"
			aria-checked={scope.includePlans}
			onclick={() => onchange({ ...scope, includePlans: !scope.includePlans })}
			style="
				display: inline-flex; align-items: center; gap: 7px; padding: 4px 0;
				border: none; background: none; cursor: pointer; font-family: inherit; font-size: 13px;
				color: hsl(var(--foreground));
			"
		>
			<CheckMark checked={scope.includePlans} />
			Include plans
		</button>
	{/if}
</div>

<style>
	.choice {
		display: flex;
		align-items: center;
		gap: 10px;
		width: 100%;
		padding: 7px 12px;
		border: none;
		background: transparent;
		color: hsl(var(--foreground));
		font-family: inherit;
		text-align: left;
		cursor: pointer;
	}
	.choice:hover {
		background: hsl(var(--accent));
	}
</style>
