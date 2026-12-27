<script lang="ts">
	interface Props {
		total: number;
		open: number;
		notDoneOnly: boolean;
		onchange: (notDoneOnly: boolean) => void;
	}

	let { total, open, notDoneOnly, onchange }: Props = $props();

	const OPTIONS = [
		{ label: 'All', value: false },
		{ label: 'Not done', value: true },
	];
</script>

<div
	style="
		display: flex; align-items: center; justify-content: space-between; gap: 12px;
		margin-bottom: 14px; padding: 0 4px;
	"
>
	<span data-e2e="done-summary" class="text-caption" style="font-variant-numeric: tabular-nums;">
		{#if notDoneOnly}
			Showing {open} of {total} records
		{:else}
			{total - open} of {total} records done
		{/if}
	</span>
	<div
		role="group"
		aria-label="Show records"
		style="display: inline-flex; background: hsl(var(--secondary)); border-radius: 8px; padding: 3px; gap: 2px;"
	>
		{#each OPTIONS as option}
			{@const active = option.value === notDoneOnly}
			<button
				type="button"
				aria-pressed={active}
				onclick={() => onchange(option.value)}
				style="
					border: none; cursor: pointer; font-family: inherit; font-weight: 500; font-size: 13px;
					padding: 4px 13px; border-radius: 6px;
					transition: background 0.12s, color 0.12s, box-shadow 0.12s;
					background: {active ? 'hsl(var(--background))' : 'transparent'};
					color: {active ? 'hsl(var(--foreground))' : 'hsl(var(--muted-foreground))'};
					box-shadow: {active ? '0 1px 2px hsl(var(--foreground) / 0.08)' : 'none'};
				"
			>
				{option.label}
			</button>
		{/each}
	</div>
</div>
