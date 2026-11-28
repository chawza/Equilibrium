<script lang="ts">
	import { Filter } from '@lucide/svelte';
	import OnboardingModal from './OnboardingModal.svelte';
	import { tagStyle } from '$lib/constants/tag-colors';
	import { themeStore } from '$lib/stores/theme.svelte';
	import type { ColorKey } from '$lib/types';

	interface Props {
		open: boolean;
		onclose: () => void;
	}

	let { open, onclose }: Props = $props();

	let isDark = $derived(themeStore.value === 'dark');

	// Illustration rows: one selected tag at full strength, the rest faded — mirrors the By tag section.
	const sampleRows: { name: string; color: ColorKey; barPct: number; active: boolean }[] = [
		{ name: 'bills', color: 'amber', barPct: 62, active: true },
		{ name: 'food', color: 'orange', barPct: 40, active: false },
		{ name: 'savings', color: 'blue', barPct: 78, active: false }
	];
	let billsStyle = $derived(tagStyle('amber', isDark));
</script>

{#snippet step(n: number)}
	<span style="
		width: 20px; height: 20px; flex-shrink: 0; margin-top: 1px;
		display: flex; align-items: center; justify-content: center;
		border-radius: 50%; background: hsl(var(--secondary));
		font-size: 11px; font-weight: 600; color: hsl(var(--foreground));
	">{n}</span>
{/snippet}

<OnboardingModal {open} {onclose} width={440}>
	<!-- Header -->
	<div style="padding: 24px 24px 16px;">
		<div style="
			width: 38px; height: 38px; margin-bottom: 14px;
			display: flex; align-items: center; justify-content: center;
			border-radius: 9px; background: hsl(var(--secondary)); color: hsl(var(--foreground));
		">
			<Filter size={18} />
		</div>
		<h2 class="text-section-heading" style="margin: 0; font-size: 17px;">
			Focus on what matters with tag filters
		</h2>
		<p class="text-caption" style="margin-top: 4px; line-height: 1.55; text-wrap: pretty;">
			Your budgets are getting busier. Pick one or more tags to narrow the ledger to just those records — handy for checking bills, food, or anything you track across months.
		</p>
	</div>

	<!-- Mini illustration: filter line + By tag rows -->
	<div style="padding: 0 24px 4px;">
		<div style="
			border: 1px solid hsl(var(--border)); border-radius: var(--radius);
			background: hsl(var(--background)); overflow: hidden;
		">
			<div style="
				display: flex; align-items: center; gap: 6px; padding: 8px 12px;
				border-bottom: 1px solid hsl(var(--border) / 0.6);
				font-size: 11px; color: hsl(var(--muted-foreground));
			">
				<span style="font-variant-numeric: tabular-nums;">4 of 11 records ·</span>
				<span style="display: inline-flex; align-items: center; gap: 4px; font-weight: 500; color: {billsStyle.text};">
					<span style="width: 5px; height: 5px; border-radius: 50%; background: {billsStyle.dot};"></span>bills
				</span>
				<span style="margin-left: auto; font-weight: 500;">Clear filter</span>
			</div>
			<div style="display: flex; flex-direction: column; gap: 2px; padding: 8px 10px;">
				{#each sampleRows as row (row.name)}
					{@const cs = tagStyle(row.color, isDark)}
					<div style="display: flex; align-items: center; gap: 10px; padding: 5px 4px; opacity: {row.active ? 1 : 0.38};">
						<span style="
							display: inline-flex; align-items: center; justify-content: center; width: 64px;
							padding: 1px 8px; border-radius: 9999px; font-size: 11px; font-weight: 500;
							background: {cs.fill}; color: {cs.text};
							box-shadow: {row.active ? `0 0 0 1.5px ${cs.dot}` : 'none'};
						">{row.name}</span>
						<span style="flex: 1; height: 6px; border-radius: 9999px; background: hsl(var(--secondary)); display: flex; overflow: hidden;">
							<span style="width: {row.barPct}%; background: hsl(var(--outflow)); border-radius: 9999px;"></span>
						</span>
					</div>
				{/each}
			</div>
		</div>
	</div>

	<!-- Numbered steps -->
	<div style="padding: 16px 24px 4px; display: flex; flex-direction: column; gap: 12px;">
		<div style="display: flex; align-items: flex-start; gap: 11px;">
			{@render step(1)}
			<span style="flex: 1; font-size: 13px; line-height: 1.55; color: hsl(var(--foreground)); text-wrap: pretty;">
				Click a tag in <strong style="font-weight: 600;">By tag</strong>, or on any record, to filter the ledger.
			</span>
		</div>
		<div style="display: flex; align-items: flex-start; gap: 11px;">
			{@render step(2)}
			<span style="flex: 1; font-size: 13px; line-height: 1.55; color: hsl(var(--foreground)); text-wrap: pretty;">
				Pick more tags to narrow it — a record must carry every selected tag. Tags you haven't picked fade out.
			</span>
		</div>
		<div style="display: flex; align-items: flex-start; gap: 11px;">
			{@render step(3)}
			<span style="flex: 1; font-size: 13px; line-height: 1.55; color: hsl(var(--foreground)); text-wrap: pretty;">
				The line above the ledger shows what's filtered. Click a tag there, or <strong style="font-weight: 600;">Clear filter</strong>, to undo.
			</span>
		</div>
	</div>

	<!-- Footer -->
	<div style="display: flex; justify-content: flex-end; padding: 14px 24px 20px;">
		<button
			type="button"
			onclick={onclose}
			style="
				font-size: 13px; font-weight: 500; padding: 7px 20px;
				border-radius: 7px; border: none;
				background: hsl(var(--foreground)); color: hsl(var(--background));
				cursor: pointer;
			"
			onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.opacity = '0.85'; }}
			onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.opacity = '1'; }}
		>Got it</button>
	</div>
</OnboardingModal>
