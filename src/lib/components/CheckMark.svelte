<script lang="ts">
	import { Check } from '@lucide/svelte';

	/** The box of a checkbox row. The button around it carries the state and the click. */
	let { checked }: { checked: boolean } = $props();
</script>

<span
	style="
		width: 16px; height: 16px; border-radius: 4px; flex-shrink: 0;
		display: flex; align-items: center; justify-content: center;
		border: 1.5px solid {checked ? 'hsl(var(--primary))' : 'hsl(var(--muted-foreground) / 0.7)'};
		background: {checked ? 'hsl(var(--primary))' : 'transparent'};
		color: hsl(var(--primary-foreground));
	"
>
	{#if checked}<Check size={11} strokeWidth={3} />{/if}
</span>
