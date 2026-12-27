<script lang="ts">
	import { Plus } from '@lucide/svelte';
	import RecordRow from './RecordRow.svelte';
	import { formatCurrency } from '$lib/utils/format';
	import type { ColumnProgress } from '$lib/utils/done-records';
	import type { Record as BudgetRec, RecordType, Tag } from '$lib/types';

	interface SavePayload {
		emoji: string;
		label: string;
		amount: number;
		notes: string | null;
		tagIds: number[];
	}

	interface Props {
		type: RecordType;
		records: BudgetRec[];
		total: number;
		editingId: number | null;
		draftRecord?: BudgetRec | null;
		onstartedit: (id: number) => void;
		onstopedit: () => void;
		onsave: (id: number, payload: SavePayload) => Promise<void>;
		ondelete: (id: number) => void;
		onadd: () => void;
		/** Tag ids currently used as the budget's tag filter (empty = no filter). */
		activeTagIds?: number[];
		ontoggletag?: (tagId: number) => void;
		/** Unfiltered column total, shown under the filtered total while a filter is active. */
		fullTotal?: number;
		/** Active filter tag names, for the "no records match" message. */
		filterTagNames?: string[];
		/** What is done and what is left. Left out when the budget is not active: no ticks then. */
		progress?: ColumnProgress;
		/** Marks a record done, or undoes that. */
		ontoggledone?: (record: BudgetRec) => void;
	}

	let {
		type, records, total, editingId, draftRecord = null, onstartedit, onstopedit, onsave, ondelete, onadd,
		activeTagIds = [], ontoggletag, fullTotal = total, filterTagNames = [], progress, ontoggledone
	}: Props = $props();

	let filtering = $derived(activeTagIds.length > 0);
	let noMatchMessage = $derived(`No ${type} carries ${filterTagNames.map((name) => `"${name}"`).join(' and ')}`);

	// Records exist, but the "Not done" filter hides them all.
	let allDone = $derived(!!progress && progress.count > 0 && progress.openCount === 0);

	let isInflow = $derived(type === 'inflow');
	let accentColor = $derived(isInflow ? 'hsl(var(--inflow))' : 'hsl(var(--outflow))');
</script>

<div style="display: flex; flex-direction: column; height: 100%;">
	<!-- Column header -->
	<div
		style="
			display: flex; align-items: center; justify-content: space-between;
			margin-bottom: 10px; padding: 0 4px;
		"
	>
		<div style="display: flex; align-items: center; gap: 6px;">
			<div
				style="
					width: 8px; height: 8px; border-radius: 50%;
					background: {accentColor}; opacity: 0.7;
				"
			></div>
			<span
				style="
					font-size: 13px; font-weight: 600; text-transform: uppercase;
					letter-spacing: 0.06em; color: hsl(var(--muted-foreground));
				"
			>
				{type}
			</span>
		</div>
		<button
			type="button"
			onclick={onadd}
			aria-label="Add {type} record"
			style="
				width: 26px; height: 26px; display: flex; align-items: center; justify-content: center;
				border-radius: 6px; border: none; background: transparent; cursor: pointer;
			"
			onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--accent))'; }}
			onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
		>
			<Plus size={14} color={accentColor} />
		</button>
	</div>

	<!-- Records list -->
	<div style="display: flex; flex-direction: column; gap: 2px;">
		{#each records as record (record.id)}
			<RecordRow
				{record}
				{type}
				{activeTagIds}
				{ontoggletag}
				editing={editingId === record.id}
				onstartedit={() => onstartedit(record.id)}
				{onstopedit}
				onsave={(payload) => onsave(record.id, payload)}
				ondelete={() => ondelete(record.id)}
				ontoggledone={progress && ontoggledone ? () => ontoggledone(record) : undefined}
			/>
		{/each}
		{#if draftRecord}
			<RecordRow
				record={draftRecord}
				{type}
				editing={true}
				isDraft
				onstartedit={() => {}}
				{onstopedit}
				onsave={(payload) => onsave(draftRecord!.id, payload)}
				ondelete={onstopedit}
			/>
		{/if}
		{#if allDone && records.length === 0 && !draftRecord}
			<div class="text-caption" style="padding: 14px 12px; text-align: center;">
				Everything is {isInflow ? 'received' : 'sent'}.
			</div>
		{:else if filtering && records.length === 0 && !draftRecord}
			<div
				data-e2e="t-account-filter-empty"
				style="
					padding: 18px 12px; border: 1px dashed hsl(var(--border)); border-radius: var(--radius);
					font-size: 12px; color: hsl(var(--muted-foreground)); text-align: center;
				"
			>
				{noMatchMessage}
			</div>
		{/if}
	</div>

	<!-- Add placeholder (hidden while a draft is open) -->
	{#if !draftRecord}
	<div style="margin-top: 6px;">
		<button
			type="button"
			onclick={onadd}
			style="
				width: 100%; padding: 10px 12px;
				border: 1.5px dashed hsl(var(--border)); border-radius: var(--radius);
				background: transparent; cursor: pointer;
				display: flex; align-items: center; justify-content: center; gap: 6px;
				color: hsl(var(--muted-foreground)); font-size: 13px;
				transition: border-color 0.15s, color 0.15s, background 0.15s;
			"
			onmouseenter={(e) => {
				const el = e.currentTarget as HTMLElement;
				el.style.borderColor = isInflow ? 'hsl(var(--inflow) / 0.4)' : 'hsl(var(--outflow) / 0.4)';
				el.style.color = accentColor;
				el.style.background = isInflow ? 'hsl(var(--inflow) / 0.04)' : 'hsl(var(--outflow) / 0.04)';
			}}
			onmouseleave={(e) => {
				const el = e.currentTarget as HTMLElement;
				el.style.borderColor = 'hsl(var(--border))';
				el.style.color = 'hsl(var(--muted-foreground))';
				el.style.background = 'transparent';
			}}
		>
			<Plus size={14} />
			Add {type}
		</button>
	</div>
	{/if}

	<!-- Spacer: pushes total to the bottom so both columns align -->
	<div style="flex: 1; min-height: 12px;"></div>

	<!-- Column total -->
	<div
		style="
			display: flex; align-items: baseline; justify-content: space-between;
			padding: 10px 12px 0; margin-top: 8px;
			border-top: 1px solid hsl(var(--border));
		"
	>
		<span
			style="
				font-size: 12px; font-weight: 500; text-transform: uppercase;
				letter-spacing: 0.04em; color: hsl(var(--muted-foreground));
			"
		>
			{filtering ? 'Filtered total' : 'Total'}
		</span>
		<span style="display: flex; flex-direction: column; align-items: flex-end; gap: 2px;">
			<span
				data-e2e="t-account-total"
				style="
					font-size: 15px; font-weight: 600; font-variant-numeric: tabular-nums;
					color: {accentColor};
				"
			>
				{formatCurrency(total)}
			</span>
			{#if filtering}
				<span
					data-e2e="t-account-full-total"
					style="font-size: 11px; color: hsl(var(--muted-foreground)); font-variant-numeric: tabular-nums;"
				>
					of {formatCurrency(fullTotal)}
				</span>
			{/if}
		</span>
	</div>

	<!-- Done count and what is left -->
	{#if progress && progress.count > 0}
		<div
			data-e2e="t-account-progress"
			style="
				display: flex; align-items: baseline; justify-content: space-between; gap: 8px;
				padding: 0 12px; margin-top: 4px; font-size: 12px; font-variant-numeric: tabular-nums;
			"
		>
			<span style="color: hsl(var(--muted-foreground));">
				{progress.count - progress.openCount} of {progress.count} done
			</span>
			<span style="font-weight: 500;">
				{#if allDone}
					All {isInflow ? 'received' : 'sent'}
				{:else}
					{formatCurrency(progress.openTotal)} left to {isInflow ? 'receive' : 'send'}
				{/if}
			</span>
		</div>
	{/if}
</div>
