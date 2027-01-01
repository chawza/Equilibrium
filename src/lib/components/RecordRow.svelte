<script lang="ts">
	import { tick, untrack } from 'svelte';
	import { X, Check, Trash2, Undo2 } from '@lucide/svelte';
	import EmojiGrid from './EmojiGrid.svelte';
	import TagBadge from './TagBadge.svelte';
	import TagEditor from './TagEditor.svelte';
	import ConfirmPopover from './ConfirmPopover.svelte';
	import { commands } from '$lib/bindings';
	import { tagsStore } from '$lib/stores/tags.svelte';
	import { caretAtPoint } from '$lib/utils/caret';
	import { formatCurrency, parseAmount, groupDigits, regroupAmount } from '$lib/utils/format';
	import { registerOpenEdit, singleFlight } from '$lib/utils/open-edits';
	import { checkRecord } from '$lib/utils/record-check';
	import type { Record as BudgetRec, RecordType, Tag } from '$lib/types';

	interface SavePayload {
		emoji: string;
		label: string;
		amount: number;
		notes: string | null;
		tagIds: number[];
	}

	interface Props {
		record: BudgetRec;
		type: RecordType;
		editing: boolean;
		/** True for the unsaved new-record row, the only one whose icon follows the label. */
		isDraft?: boolean;
		onstartedit: () => void;
		onstopedit: () => void;
		/** Persists the record and its tags. Rejects with the reason when it can't be saved. */
		onsave: (payload: SavePayload) => Promise<void>;
		ondelete: () => void;
		/** Tag ids currently used as the budget's tag filter. */
		activeTagIds?: number[];
		/** Clicking a tag badge in view mode toggles it as a filter. */
		ontoggletag?: (tagId: number) => void;
		/** Marks the record done, or undoes that. Left out when the budget is not active. */
		ontoggledone?: () => void;
	}

	let {
		record, type, editing, isDraft = false, onstartedit, onstopedit, onsave, ondelete,
		activeTagIds = [], ontoggletag, ontoggledone
	}: Props = $props();

	let done = $derived(!!ontoggledone && record.isDone);
	let labelButton: HTMLButtonElement | undefined = $state();

	// Edit state (reset whenever editing becomes true)
	let editLabel = $state(record.label);
	let editAmount = $state(record.amount > 0 ? groupDigits(String(record.amount)) : '');
	let editEmoji = $state(record.emoji);
	let editNotes = $state(record.notes ?? '');
	let editTags = $state<Tag[]>(record.tags);
	let saveError = $state('');
	let labelInvalid = $state(false);
	let amountInvalid = $state(false);
	let showEmojiPicker = $state(false);

	// Whether the icon is settled: picked in the picker, or already saved on the record.
	// When false (a new record without a pick), save uses the backend's suggestion.
	let manualEmoji = $state(false);
	// Latest suggestion returned by the backend (shown in the picker's Suggested slot).
	let suggestedEmoji = $state('📝');

	// Sync edit state only when ENTERING edit mode (editing: false → true).
	// Wrap the body in untrack so changes to `record` while already editing
	// don't re-fire and reset the user's draft.
	$effect(() => {
		if (editing) {
			untrack(() => {
				editLabel = record.label;
				editAmount = record.amount > 0 ? groupDigits(String(record.amount)) : '';
				editEmoji = record.emoji;
				editNotes = record.notes ?? '';
				editTags = record.tags;
				clearErrors();
				showEmojiPicker = false;
				manualEmoji = !isDraft;
				suggestedEmoji = record.emoji;
			});
		}
	});

	/** Ask the Rust backend for a suggestion. Updates suggestedEmoji. */
	async function refreshSuggestion() {
		const trimmed = editLabel.trim();
		if (!trimmed) { suggestedEmoji = '📝'; return; }
		suggestedEmoji = await commands.autoSuggestEmoji(trimmed);
	}

	// Debounced live suggestion — updates as the user types (200ms delay).
	// Keeps the picker's Suggested slot current; it never replaces a settled icon.
	$effect(() => {
		if (!editing) return;
		const label = editLabel;
		const timer = setTimeout(() => refreshSuggestion(), 200);
		return () => clearTimeout(timer);
	});

	// While the row is open, the page can save it before closing it.
	$effect(() => {
		if (editing) return registerOpenEdit('record', handleSave);
	});

	function clearErrors() {
		saveError = '';
		labelInvalid = false;
		amountInvalid = false;
	}

	function hasChanges(): boolean {
		const editTagIds = editTags.map((tag) => tag.id);
		return (
			editLabel.trim() !== record.label ||
			parseAmount(editAmount) !== record.amount ||
			(editNotes.trim() || null) !== (record.notes ?? null) ||
			(manualEmoji && editEmoji !== record.emoji) ||
			editTagIds.length !== record.tags.length ||
			record.tags.some((tag) => !editTagIds.includes(tag.id))
		);
	}

	/**
	 * Save and close, or just close when nothing changed (e.g. an untouched new record).
	 * If the record is invalid or rejected, the row stays open with the edits in it.
	 */
	const handleSave = singleFlight(async () => {
		clearErrors();
		if (!hasChanges()) {
			onstopedit();
			return true;
		}
		const amount = parseAmount(editAmount);
		const check = checkRecord(editLabel, amount);
		labelInvalid = check.labelInvalid;
		amountInvalid = check.amountInvalid;
		if (check.message) {
			saveError = check.message;
			return false;
		}
		try {
			let emoji = editEmoji;
			if (!manualEmoji) {
				// No manual pick — get the authoritative backend suggestion.
				await refreshSuggestion();
				emoji = suggestedEmoji;
			}
			await onsave({
				emoji,
				label: editLabel.trim(),
				amount,
				notes: editNotes.trim() || null,
				tagIds: editTags.map((tag) => tag.id),
			});
		} catch (e) {
			saveError = `Not saved: ${e instanceof Error ? e.message : String(e)}`;
			return false;
		}
		onstopedit();
		return true;
	});

	async function returnFocus() {
		await tick();
		if (document.activeElement === document.body) labelButton?.focus();
	}

	async function handleSaveAndReturnFocus() {
		if (await handleSave()) await returnFocus();
	}

	async function handleCancel() {
		onstopedit();
		await returnFocus();
	}

	function handleTagsChange(tagIds: number[]) {
		const knownTags = [...editTags, ...tagsStore.list] as Tag[];
		editTags = tagIds
			.map((tagId) => knownTags.find((tag) => tag.id === tagId))
			.filter((tag): tag is Tag => !!tag);
	}

	function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'Enter') { e.preventDefault(); handleSaveAndReturnFocus(); }
		if (e.key === 'Escape') handleCancel();
	}

	function handleLabelChange(val: string) {
		editLabel = val;
	}

	function handleAmountInput(e: Event) {
		const input = e.currentTarget as HTMLInputElement;
		const { value, cursor } = regroupAmount(
			input.value,
			input.selectionStart ?? input.value.length,
			(e as InputEvent).inputType === 'deleteContentForward'
		);
		// Written here because Svelte skips the update when only a dot was removed.
		input.value = value;
		input.setSelectionRange(cursor, cursor);
		editAmount = value;
	}

	/**
	 * Clicking an amount to open the row and then clicking the field counts as a double
	 * click, which selects the whole amount, so the next Backspace would clear it.
	 * Place the cursor instead. A double click inside the open field still selects all.
	 */
	function handleAmountMouseDown(e: MouseEvent) {
		const input = e.currentTarget as HTMLInputElement;
		if (e.button !== 0 || e.detail < 2 || document.activeElement === input) return;
		e.preventDefault();
		const position = caretAtPoint(input, e.clientX);
		input.focus();
		input.setSelectionRange(position, position);
	}

	let accentColor = $derived(type === 'inflow' ? 'hsl(var(--inflow))' : 'hsl(var(--outflow))');
</script>

{#if editing}
	<!-- ─── Edit mode ─── -->
	<div
		style="
			background: hsl(var(--card)); border: 1px solid hsl(var(--ring));
			border-radius: var(--radius); padding: 10px 12px;
			display: flex; flex-direction: column; gap: 8px;
			box-shadow: 0 0 0 2px hsl(var(--ring) / 0.08);
			{record.isAdjustment ? 'border-left: 3px solid #D97706;' : ''}
		"
	>
		<!-- Row 1: emoji + label + amount -->
		<div style="display: flex; align-items: center; gap: 8px;">
			<!-- Emoji button -->
			<div style="position: relative; flex-shrink: 0;">
				<button
					type="button"
					onclick={() => { showEmojiPicker = !showEmojiPicker; }}
					style="
						width: 32px; height: 32px; display: flex; align-items: center; justify-content: center;
						border: 1px solid hsl(var(--border)); border-radius: 6px;
						background: hsl(var(--secondary)); cursor: pointer; font-size: 16px;
					"
				>
					{manualEmoji ? editEmoji : suggestedEmoji}
				</button>
				{#if showEmojiPicker}
					<EmojiGrid
						selected={editEmoji}
						suggested={suggestedEmoji}
						onselect={(e) => { editEmoji = e; manualEmoji = true; showEmojiPicker = false; }}
						onclose={() => (showEmojiPicker = false)}
					/>
				{/if}
			</div>

			<!-- Label input -->
			<div style="flex: 1; min-width: 0;">
				<input
					type="text"
					autofocus
					value={editLabel}
					placeholder="Label"
					oninput={(e) => handleLabelChange((e.currentTarget as HTMLInputElement).value)}
					onkeydown={handleKeyDown}
					aria-invalid={labelInvalid}
					style="
						width: 100%; height: 34px; padding: 0 10px; font-size: 14px;
						border: 1px solid {labelInvalid ? 'hsl(var(--destructive))' : 'hsl(var(--input))'}; border-radius: var(--radius);
						background: hsl(var(--background)); color: hsl(var(--foreground));
						outline: none; transition: border-color 0.15s; box-sizing: border-box;
					"
					onfocus={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--ring))'; }}
					onblur={(e) => { (e.currentTarget as HTMLElement).style.borderColor = labelInvalid ? 'hsl(var(--destructive))' : 'hsl(var(--input))'; }}
				/>
			</div>

			<!-- Amount input -->
			<div style="position: relative; flex-shrink: 0; width: 140px;">
				<span
					style="
						position: absolute; left: 10px; top: 50%; transform: translateY(-50%);
						font-size: 13px; font-weight: 500; color: hsl(var(--muted-foreground));
						pointer-events: none;
					"
				>Rp</span>
				<input
					type="text"
					inputmode="numeric"
					value={editAmount}
					placeholder="0"
					oninput={handleAmountInput}
					onmousedown={handleAmountMouseDown}
					onkeydown={handleKeyDown}
					aria-invalid={amountInvalid}
					style="
						width: 100%; height: 34px; padding: 0 10px 0 32px; font-size: 14px;
						font-variant-numeric: tabular-nums; text-align: right;
						border: 1px solid {amountInvalid ? 'hsl(var(--destructive))' : 'hsl(var(--input))'}; border-radius: var(--radius);
						background: hsl(var(--background)); color: hsl(var(--foreground));
						outline: none; transition: border-color 0.15s; box-sizing: border-box;
					"
					onfocus={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--ring))'; }}
					onblur={(e) => { (e.currentTarget as HTMLElement).style.borderColor = amountInvalid ? 'hsl(var(--destructive))' : 'hsl(var(--input))'; }}
				/>
			</div>
		</div>

		<!-- Row 2: notes -->
		<input
			type="text"
			value={editNotes}
			oninput={(e) => (editNotes = (e.currentTarget as HTMLInputElement).value)}
			onkeydown={handleKeyDown}
			placeholder="Add a note…"
			style="
				width: 100%; height: 30px; padding: 0 10px 0 40px; font-size: 13px;
				border: 1px solid hsl(var(--input)); border-radius: 6px; outline: none;
				background: hsl(var(--background)); color: hsl(var(--foreground));
				box-sizing: border-box; transition: border-color 0.15s;
			"
			onfocus={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--ring))'; }}
			onblur={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--input))'; }}
		/>

		{#if saveError}
			<p role="alert" style="font-size: 12px; color: hsl(var(--destructive)); margin: 0; padding-left: 40px;">
				{saveError}
			</p>
		{/if}

		<!-- Row 3: tag editor + actions -->
		<div style="display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; padding-left: 40px;">
			<TagEditor
				tags={editTags}
				align={type === 'outflow' ? 'right' : 'left'}
				onchange={handleTagsChange}
			/>
			<div style="display: flex; gap: 4px; flex-shrink: 0;">
				<button
					type="button"
					onclick={handleCancel}
					aria-label="Cancel edit"
					style="
						width: 26px; height: 26px; display: flex; align-items: center; justify-content: center;
						border-radius: 6px; border: none; background: transparent;
						color: hsl(var(--foreground)); cursor: pointer;
					"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--secondary))'; }}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
				>
					<X size={14} />
				</button>
				<button
					type="button"
					onclick={handleSaveAndReturnFocus}
					aria-label="Save record"
					style="
						width: 26px; height: 26px; display: flex; align-items: center; justify-content: center;
						border-radius: 6px; border: none; background: hsl(var(--secondary));
						color: hsl(var(--secondary-foreground)); cursor: pointer;
					"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.opacity = '0.8'; }}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.opacity = '1'; }}
				>
					<Check size={14} />
				</button>
			</div>
		</div>
	</div>
{:else}
	<!-- ─── View mode ─── -->
	<!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
	<div
		onclick={onstartedit}
		class="record-row"
		class:done
		data-e2e="record-row"
		data-done={done}
		style="
			border-radius: var(--radius); padding: 8px 12px; cursor: pointer;
			transition: background 0.1s, border-color 0.1s;
			display: flex; flex-direction: column; gap: 4px;
			{record.isAdjustment ? 'border-left: 3px solid #D97706;' : ''}
		"
	>
		<!-- Top row: emoji + label + amount, then tick + delete on hover -->
		<div style="display: flex; align-items: center; gap: 8px;">
			<span class="fades" style="font-size: 16px; line-height: 1; width: 22px; text-align: center; flex-shrink: 0;">
				{record.emoji}
			</span>
			<button type="button" class="text-card-title record-label" bind:this={labelButton}>
				<span class="fades">{record.label || '—'}</span>
			</button>
			<span
				class="text-amount fades"
				style="color: {accentColor}; flex-shrink: 0; font-variant-numeric: tabular-nums;"
			>
				{formatCurrency(record.amount)}
			</span>
			<div class="actions">
				{#if ontoggledone}
					<button
						type="button"
						class="tick"
						aria-label="{done ? 'Mark as not done' : 'Mark as done'}: {record.label}"
						title={done ? 'Mark as not done' : 'Mark as done'}
						onclick={(e) => { e.stopPropagation(); ontoggledone(); }}
					>
						{#if done}<Undo2 size={13} />{:else}<Check size={14} />{/if}
					</button>
				{/if}
				<ConfirmPopover message="Delete this record?" onconfirm={ondelete}>
					<button
						type="button"
						aria-label="Delete record"
						style="
							width: 26px; height: 26px; display: flex; align-items: center; justify-content: center;
							border-radius: 6px; border: none; background: transparent;
							color: hsl(var(--muted-foreground)); cursor: pointer;
						"
						onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--secondary))'; }}
						onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
					>
						<Trash2 size={13} />
					</button>
				</ConfirmPopover>
			</div>
		</div>

		<!-- Notes line -->
		{#if record.notes}
			<div
				class="fades"
				style="
					padding-left: 30px; font-size: 12px; color: hsl(var(--muted-foreground));
					line-height: 1.4; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
				"
			>
				{record.notes}
			</div>
		{/if}

		<!-- Tags -->
		{#if record.tags.length > 0}
			<div class="fades" style="display: flex; gap: 4px; padding-left: 30px; flex-wrap: wrap;">
				{#each record.tags as tag}
					<TagBadge
						{tag}
						active={activeTagIds.includes(tag.id)}
						onclick={ontoggletag ? () => ontoggletag(tag.id) : undefined}
					/>
				{/each}
			</div>
		{/if}
	</div>
{/if}

<style>
	.record-row {
		background: hsl(var(--card));
		border: 1px solid transparent;
	}
	.record-row:hover {
		background: hsl(var(--accent));
		border-color: hsl(var(--border));
	}
	.record-label {
		appearance: none;
		flex: 1;
		min-width: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		text-align: left;
		cursor: inherit;
	}
	.record-label > span {
		display: block;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.fades {
		transition: opacity 0.15s;
	}
	.done .fades {
		opacity: 0.55;
	}
	/* No room is kept for the buttons at rest, so amounts line up with the total. */
	.actions {
		display: flex;
		flex-shrink: 0;
		width: 0;
		margin-left: -8px;
		overflow: hidden;
		opacity: 0;
		transition: width 0.12s ease-out, margin-left 0.12s ease-out, opacity 0.12s;
	}
	.record-row:hover .actions,
	.actions:has(:focus-visible) {
		width: 26px;
		margin-left: 0;
		overflow: visible;
		opacity: 1;
	}
	.record-row:hover .actions:has(.tick),
	.actions:has(.tick):has(:focus-visible) {
		width: 52px;
	}
	.tick {
		width: 26px;
		height: 26px;
		padding: 0;
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		border: none;
		border-radius: 6px;
		background: transparent;
		color: hsl(var(--muted-foreground));
		cursor: pointer;
	}
	.tick:hover {
		background: hsl(var(--secondary));
		color: hsl(var(--foreground));
	}
	@media (prefers-reduced-motion: reduce) {
		.actions,
		.fades {
			transition: none;
		}
	}
</style>
