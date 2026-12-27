<script lang="ts">
	import { formatCurrency } from '$lib/utils/format';
	import type { ColumnProgress } from '$lib/utils/done-records';

	interface Props {
		inflow: ColumnProgress;
		outflow: ColumnProgress;
		oncancel: () => void;
		onconfirm: () => void;
	}

	let { inflow, outflow, oncancel, onconfirm }: Props = $props();

	const parts = $derived(
		[
			{ noun: 'outflow', progress: outflow },
			{ noun: 'inflow', progress: inflow },
		]
			.filter(({ progress }) => progress.openCount > 0)
			.map(({ noun, progress }) =>
				`${progress.openCount} ${noun}${progress.openCount !== 1 ? 's' : ''} (${formatCurrency(progress.openTotal)})`
			)
	);
	const verb = $derived(inflow.openCount + outflow.openCount === 1 ? 'is' : 'are');

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') { e.preventDefault(); oncancel(); }
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
	onclick={(e) => { if (e.target === e.currentTarget) oncancel(); }}
	role="dialog"
	aria-modal="true"
	aria-labelledby="close-budget-title"
	tabindex="-1"
	style="
		position: fixed; inset: 0; z-index: 500;
		display: flex; align-items: center; justify-content: center; padding: 24px;
		background: rgba(9,11,16,0.55); backdrop-filter: blur(2px);
		animation: onbOverlayIn 0.15s ease-out;
	"
>
	<div
		style="
			width: 100%; max-width: 420px;
			background: hsl(var(--card));
			border: 1px solid hsl(var(--border));
			border-radius: calc(var(--radius) + 2px);
			box-shadow: 0 14px 44px rgba(0,0,0,0.28);
			overflow: hidden;
		"
	>
		<div style="padding: 20px 22px;">
			<h2 id="close-budget-title" class="text-section-heading" style="margin-bottom: 4px;">
				Close with records not done?
			</h2>
			<p style="font-size: 13px; color: hsl(var(--muted-foreground)); margin: 0;">
				{parts.join(' and ')} {verb} not marked done. Ticking is only for active budgets, so reopen
				it if you need to change them.
			</p>
		</div>
		<div
			style="
				display: flex; justify-content: flex-end; gap: 8px; padding: 12px 18px;
				border-top: 1px solid hsl(var(--border)); background: hsl(var(--muted) / 0.3);
			"
		>
			<button
				type="button"
				onclick={oncancel}
				style="
					font-size: 13px; font-weight: 500; padding: 5px 12px; border-radius: 6px; border: none;
					background: transparent; color: hsl(var(--muted-foreground)); cursor: pointer; font-family: inherit;
				"
			>
				Keep it active
			</button>
			<!-- svelte-ignore a11y_autofocus -->
			<button
				type="button"
				autofocus
				onclick={onconfirm}
				style="
					font-size: 13px; font-weight: 500; padding: 5px 12px; border-radius: 6px; border: none;
					background: hsl(var(--primary)); color: hsl(var(--primary-foreground)); cursor: pointer; font-family: inherit;
				"
			>
				Close budget
			</button>
		</div>
	</div>
</div>
