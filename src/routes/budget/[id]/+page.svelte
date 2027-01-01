<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { page } from '$app/stores';
	import { afterNavigate, beforeNavigate, goto } from '$app/navigation';
	import { ChevronLeft, Pencil, Check, X, Calendar, Trash2, Plus, Upload, ArrowRight } from '@lucide/svelte';
	import { toast } from 'svelte-sonner';
	import { budgetsStore } from '$lib/stores/budgets.svelte';
	import { tagsStore } from '$lib/stores/tags.svelte';
	import { themeStore } from '$lib/stores/theme.svelte';
	import TAccountColumn from '$lib/components/TAccountColumn.svelte';
	import StatusStepper from '$lib/components/StatusStepper.svelte';
	import ConfirmPopover from '$lib/components/ConfirmPopover.svelte';
	import BudgetTagSummary from '$lib/components/BudgetTagSummary.svelte';
	import BudgetNotes from '$lib/components/BudgetNotes.svelte';
	import BudgetTagFilterBar from '$lib/components/BudgetTagFilterBar.svelte';
	import DoneFilterBar from '$lib/components/DoneFilterBar.svelte';
	import CloseBudgetModal from '$lib/components/CloseBudgetModal.svelte';
	import { hasOpenEdits, registerOpenEdit, saveOpenEdits } from '$lib/utils/open-edits';
	import { InlineEdit } from '$lib/utils/inline-edit.svelte';
	import { columnProgress } from '$lib/utils/done-records';
	import { matchesTagFilter, toggleTagId, countDistinctTags } from '$lib/utils/tag-filter';
	import { formatCurrency, formatDate, shouldAutoActivate } from '$lib/utils/format';
	import { dateFormatStore } from '$lib/stores/dateformat.svelte';
	import type { BudgetStatus, RecordType, Tag, Record as BudgetRec } from '$lib/types';
	import { onboardingStore } from '$lib/stores/onboarding.svelte';

	const budgetId = $derived(parseInt($page.params.id ?? '0', 10));

	// ── Lifecycle ──────────────────────────────────────────────────────────────
	onMount(() => {
		budgetsStore.loadOne(budgetId);
		tagsStore.load();
	});

	// ── Derived T-account values ───────────────────────────────────────────────
	let inflowRecords = $derived(budgetsStore.current?.records.filter((record) => record.type === 'inflow') ?? []);
	let outflowRecords = $derived(budgetsStore.current?.records.filter((record) => record.type === 'outflow') ?? []);
	let totalInflow = $derived(inflowRecords.reduce((sum, record) => sum + record.amount, 0));
	let totalOutflow = $derived(outflowRecords.reduce((sum, record) => sum + record.amount, 0));
	let balanceGap = $derived(totalOutflow - totalInflow);
	let balanceEmpty = $derived(totalInflow === 0 && totalOutflow === 0);
	let balanceBalanced = $derived(!balanceEmpty && balanceGap === 0);
	let balanceOver = $derived(balanceGap > 0);
	let balanceUnder = $derived(balanceGap < 0);
	let balanceNeedlePct = $derived.by(() => {
		const denom = totalInflow > 0 ? totalInflow : totalOutflow;
		const ratio = denom > 0 ? Math.max(-1, Math.min(1, balanceGap / denom)) : 0;
		return balanceEmpty ? 50 : 50 + ratio * 50;
	});

	// ── Onboarding guides: first-budget guide (empty budget) and tag filter guide ─
	// Uses $effect (not onMount) because records arrive async via the store.
	let guideChecked = $state(false);
	$effect(() => {
		if (guideChecked || budgetsStore.loadingCurrent || !budgetsStore.current) return;
		guideChecked = true;
		onboardingStore.maybeShowBudgetGuide(budgetsStore.current.records.length === 0);
		onboardingStore.maybeShowTagFilterGuide(budgetsStore.list.length, countDistinctTags(budgetsStore.current.records));
	});

	// ── Auto-activate a plan budget whose start date has arrived (issue #13) ────
	let autoActivateChecked = $state(false);
	$effect(() => {
		if (autoActivateChecked || budgetsStore.loadingCurrent || budgetsStore.current?.id !== budgetId) return;
		autoActivateChecked = true;
		const budget = budgetsStore.current;
		if (!shouldAutoActivate(budget)) return;
		budgetsStore
			.updateMeta(budget.id, budget.name, budget.startDate, budget.endDate, 'active')
			.then(() => toast.info('Budget is now active — its start date has arrived'))
			.catch((e) => toast.error(`Failed to activate budget: ${e instanceof Error ? e.message : String(e)}`));
	});

	// ── Record editing state ────────────────────────────────────────────────────
	const DRAFT_ID = -1;
	let editingId = $state<number | null>(null);

	// ── Autofocus a record on arrival (issue #8) ─────────────────────────────────
	// When navigated here with `?focus=<recordId>` (e.g. from the tag detail record
	// list), open that record in edit mode so its label input is focused/editable.
	// Uses $effect because records load async via the store; runs once via the guard.
	let focusApplied = $state(false);
	$effect(() => {
		if (focusApplied || budgetsStore.loadingCurrent || !budgetsStore.current) return;
		const raw = $page.url.searchParams.get('focus');
		if (!raw) {
			focusApplied = true;
			return;
		}
		const id = parseInt(raw, 10);
		if (!Number.isNaN(id) && budgetsStore.current.records.some((record) => record.id === id)) {
			editingId = id;
		}
		focusApplied = true;
		// Strip the param so a manual refresh won't re-open edit mode.
		goto(`/budget/${budgetId}`, { replaceState: true, keepFocus: true, noScroll: true });
	});

	// Local-only draft row — not persisted until the user saves.
	let draftType = $state<RecordType | null>(null);
	let draftRecord = $derived<BudgetRec | null>(
		draftType
			? {
					id: DRAFT_ID,
					budgetId,
					type: draftType,
					emoji: '📝',
					label: '',
					amount: 0,
					notes: undefined,
					isAdjustment: false,
					isDone: false,
					tags: []
				}
			: null
	);

	/** Save the open record before another one opens. False if it has to stay open. */
	async function closeOpenRecord(): Promise<boolean> {
		if (editingId === null) return true;
		if (!(await saveOpenEdits('record'))) return false;
		// Let the closed row unmount, so a new draft doesn't inherit its fields.
		await tick();
		return true;
	}

	async function handleStartEdit(id: number) {
		if (await closeOpenRecord()) editingId = id;
	}

	async function handleAdd(type: RecordType) {
		if (!(await closeOpenRecord())) return;
		draftType = type;
		editingId = DRAFT_ID;
	}

	function handleStopEdit() {
		draftType = null;
		editingId = null;
	}

	/** Persist a record row. Rejections reach the row, which stays open and shows the reason. */
	async function handleSave(
		id: number,
		payload: { emoji: string; label: string; amount: number; notes: string | null; tagIds: number[] }
	) {
		if (id === DRAFT_ID) {
			const created = await budgetsStore.addRecord(
				budgetId,
				draftType!,
				payload.emoji,
				payload.label,
				payload.amount,
				payload.notes
			);
			if (!payload.tagIds.length) return;
			try {
				await budgetsStore.setRecordTags(created.id, payload.tagIds);
			} catch (e) {
				// The record exists now, so don't keep the draft open: saving it again would add a copy.
				toast.error(`Record saved without its tags: ${e instanceof Error ? e.message : String(e)}`);
			}
			return;
		}
		await budgetsStore.editRecord(id, payload.emoji, payload.label, payload.amount, payload.notes);
		const savedTagIds = budgetsStore.current?.records.find((record) => record.id === id)?.tags.map((tag) => tag.id) ?? [];
		const tagsChanged =
			savedTagIds.length !== payload.tagIds.length || savedTagIds.some((tagId) => !payload.tagIds.includes(tagId));
		if (tagsChanged) await budgetsStore.setRecordTags(id, payload.tagIds);
	}

	// ── Leaving the page ───────────────────────────────────────────────────────
	let backTarget = '/';

	afterNavigate(({ from, to }) => {
		if (from?.route.id == null || from.url.pathname === to?.url.pathname) return;
		backTarget = from.url.pathname + from.url.search;
	});

	function goBack() {
		return goto(backTarget);
	}

	// Save the open name, dates, note or record first. If one can't be saved, stay on the page.
	beforeNavigate((navigation) => {
		const target = navigation.to?.url;
		if (!target || navigation.willUnload || !hasOpenEdits()) return;
		if (target.pathname === $page.url.pathname) return;
		navigation.cancel();
		saveOpenEdits().then(async (allSaved) => {
			if (!allSaved) return;
			// Let the closed editors unregister, or this navigation would be held too.
			await tick();
			await goto(target);
		});
	});

	async function handleDelete(id: number) {
		try {
			await budgetsStore.removeRecord(id);
			if (editingId === id) editingId = null;
			toast.success('Record deleted');
		} catch (e) {
			toast.error(`Failed to delete record: ${e instanceof Error ? e.message : String(e)}`);
		}
	}

	// ── Tag filter (issue #24) ─────────────────────────────────────────────────
	// Screen-only state (not persisted). The balance meter and the By tag summary
	// always use every record; only the T columns are filtered.
	let selectedTagIds = $state<number[]>([]);

	// Tags present in this budget, resolved from the records so renames/recolors show immediately.
	let budgetTagsById = $derived(
		new Map((budgetsStore.current?.records ?? []).flatMap((record) => record.tags.map((tag) => [tag.id, tag] as const)))
	);
	// A selected tag that no longer appears on any record (untagged/deleted) silently drops out.
	let activeTags = $derived(selectedTagIds.map((id) => budgetTagsById.get(id)).filter((tag): tag is Tag => !!tag));
	let activeTagIds = $derived(activeTags.map((tag) => tag.id));
	let activeTagNames = $derived(activeTags.map((tag) => tag.name));
	let filtering = $derived(activeTagIds.length > 0);

	// The record being edited stays visible even if an edit drops its matching tag.
	let visibleInflow = $derived(inflowRecords.filter(isVisible));
	let visibleOutflow = $derived(outflowRecords.filter(isVisible));
	let matchedRecords = $derived((budgetsStore.current?.records ?? []).filter((record) => matchesTagFilter(record, activeTagIds)));
	let inflowProgress = $derived(columnProgress(matchedRecords.filter((record) => record.type === 'inflow')));
	let outflowProgress = $derived(columnProgress(matchedRecords.filter((record) => record.type === 'outflow')));

	// ── Done ticks: only while the budget is active ────────────────────────────
	let canTick = $derived(budgetsStore.current?.status === 'active');
	let notDoneOnly = $state(false);
	let doneFilterOn = $derived(canTick && notDoneOnly);

	function isVisible(record: BudgetRec): boolean {
		if (record.id === editingId) return true;
		return matchesTagFilter(record, activeTagIds) && !(doneFilterOn && record.isDone);
	}

	async function handleToggleDone(record: BudgetRec) {
		try {
			await budgetsStore.setRecordDone(record.id, !record.isDone);
		} catch (e) {
			toast.error(`Failed to update record: ${e instanceof Error ? e.message : String(e)}`);
		}
	}

	function handleToggleTag(tagId: number) {
		selectedTagIds = toggleTagId(activeTagIds, tagId);
		onboardingStore.markTagFilterUsed();
	}

	function handleClearTagFilter() {
		selectedTagIds = [];
	}

	// ── Budget name and dates inline editing ───────────────────────────────────
	let nameInput = $state<HTMLInputElement>();
	let endDateInput = $state<HTMLInputElement>();

	const nameEdit = new InlineEdit(
		{ name: '' },
		{
			check: (draft) => (draft.name.trim() ? '' : 'Enter a name.'),
			persist: async (draft) => {
				const budget = budgetsStore.current;
				if (!budget) return;
				await budgetsStore.updateMeta(budget.id, draft.name.trim(), budget.startDate, budget.endDate, budget.status);
			}
		}
	);
	const datesEdit = new InlineEdit(
		{ start: '', end: '' },
		{
			check: (draft) => (draft.start && draft.end ? '' : 'Enter both dates.'),
			persist: async (draft) => {
				const budget = budgetsStore.current;
				if (!budget) return;
				await budgetsStore.updateMeta(budget.id, budget.name, draft.start, draft.end, budget.status);
			}
		}
	);

	/** Save an editor. If it has to stay open, bring it back into view with its reason. */
	async function saveName(): Promise<boolean> {
		const closed = await nameEdit.save();
		if (!closed) nameInput?.focus();
		return closed;
	}

	async function saveDates(): Promise<boolean> {
		const closed = await datesEdit.save();
		if (!closed) endDateInput?.focus();
		return closed;
	}

	// While an editor is open, the page can save it before leaving.
	$effect(() => {
		if (nameEdit.isOpen) return registerOpenEdit('header', saveName);
	});
	$effect(() => {
		if (datesEdit.isOpen) return registerOpenEdit('header', saveDates);
	});

	function startEditName() {
		const budget = budgetsStore.current;
		if (budget) nameEdit.open({ name: budget.name });
	}

	function startEditDates() {
		const budget = budgetsStore.current;
		if (budget) datesEdit.open({ start: budget.startDate, end: budget.endDate });
	}

	function handleNameKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') { e.preventDefault(); saveName(); }
		if (e.key === 'Escape') nameEdit.cancel();
	}

	function handleDatesKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter') { e.preventDefault(); saveDates(); }
		if (e.key === 'Escape') datesEdit.cancel();
	}

	// ── Status change ─────────────────────────────────────────────────────────
	let confirmingClose = $state(false);
	let openInflow = $derived(columnProgress(inflowRecords));
	let openOutflow = $derived(columnProgress(outflowRecords));

	function handleStatusPick(newStatus: BudgetStatus) {
		const hasOpenRecords = openInflow.openCount + openOutflow.openCount > 0;
		if (canTick && newStatus === 'closed' && hasOpenRecords) confirmingClose = true;
		else handleStatusChange(newStatus);
	}

	async function handleStatusChange(newStatus: BudgetStatus) {
		confirmingClose = false;
		const budget = budgetsStore.current;
		if (!budget) return;
		try {
			await budgetsStore.updateMeta(budget.id, budget.name, budget.startDate, budget.endDate, newStatus);
			toast.success(`Status changed to ${newStatus}`);
		} catch (e) {
			toast.error(`Failed to change status: ${e instanceof Error ? e.message : String(e)}`);
		}
	}

	// ── Budget delete ─────────────────────────────────────────────────────────
	async function handleDeleteBudget() {
		const budget = budgetsStore.current;
		if (!budget) return;
		try {
			await budgetsStore.delete(budget.id);
			toast.success('Budget deleted');
			// Close open editors: there is no budget left to save them to.
			nameEdit.cancel();
			datesEdit.cancel();
			await tick();
			await goto('/');
		} catch (e) {
			toast.error(`Failed to delete budget: ${e instanceof Error ? e.message : String(e)}`);
		}
	}

	// ── Balance summary colors ─────────────────────────────────────────────────
	const BAL_GREEN = 'hsl(var(--inflow))';
	const BAL_AMBER = '#E0A02E';
	const BAL_OVER = '#D98A52';
	let balanceAccent = $derived(
		balanceEmpty ? 'hsl(var(--muted-foreground))' :
		balanceBalanced ? BAL_GREEN :
		balanceOver ? BAL_OVER :
		BAL_AMBER
	);

	// ── Keyboard: Escape → back (only when nothing is open or in edit mode) ────────────
	function handleBudgetFormKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			// An open popup or dialog takes Escape first (see utils/dismiss.ts).
			// Defer to active editors — their input-level handlers fire first.
			if (editingId !== null || nameEdit.isOpen || datesEdit.isOpen) return;
			const target = e.target as HTMLElement;
			if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA') return;
			goBack();
		}
	}
</script>

<svelte:window onkeydown={handleBudgetFormKeydown} />

<div class="page-enter" style="max-width: 800px; margin: 0 auto;">

	{#if budgetsStore.loadingCurrent}
		<div class="text-caption" style="text-align: center; padding: 40px 0;">Loading…</div>

	{:else if budgetsStore.currentError}
		<div class="text-caption" style="color: hsl(var(--destructive)); padding: 40px 0; text-align: center;">
			{budgetsStore.currentError}
		</div>

	{:else if !budgetsStore.current}
		<div class="text-caption" style="text-align: center; padding: 40px 0;">Budget not found.</div>

	{:else}
		{@const budget = budgetsStore.current}

		<!-- ── Header ────────────────────────────────────────────────────────── -->
		<div style="display: flex; align-items: center; gap: 12px; margin-bottom: 6px;">
			<!-- Back button -->
			<button
				onclick={goBack}
				aria-label="Back"
				style="
					display: flex; align-items: center; justify-content: center;
					width: 32px; height: 32px; border-radius: 8px;
					border: none; background: transparent; cursor: pointer;
					color: hsl(var(--muted-foreground)); flex-shrink: 0;
					transition: background 0.12s;
				"
				onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--accent))'; }}
				onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
			>
				<ChevronLeft size={18} />
			</button>

			<!-- Budget name (inline-editable) -->
			{#if nameEdit.isOpen}
				<input
					type="text"
					autofocus
					bind:this={nameInput}
					bind:value={nameEdit.draft.name}
					aria-label="Budget name"
					aria-invalid={!!nameEdit.error}
					onkeydown={handleNameKeydown}
					style="
						flex: 1; min-width: 0; height: 36px; padding: 0 8px;
						font-size: 24px; font-weight: 600; letter-spacing: -0.025em;
						border: 1px solid {nameEdit.error ? 'hsl(var(--destructive))' : 'hsl(var(--ring))'}; border-radius: var(--radius);
						background: hsl(var(--background)); color: hsl(var(--foreground));
						outline: none;
					"
				/>
				<button
					onclick={() => nameEdit.cancel()}
					aria-label="Cancel rename"
					style="width:26px;height:26px;display:flex;align-items:center;justify-content:center;border-radius:6px;border:none;background:transparent;cursor:pointer;color:hsl(var(--muted-foreground));"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background='hsl(var(--secondary))';}}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background='transparent';}}
				><X size={14} /></button>
				<button
					onclick={saveName}
					aria-label="Save name"
					style="width:26px;height:26px;display:flex;align-items:center;justify-content:center;border-radius:6px;border:none;background:hsl(var(--secondary));cursor:pointer;color:hsl(var(--secondary-foreground));"
				><Check size={14} /></button>
			{:else}
				<h1
					class="text-page-title"
					style="flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; cursor: text;"
					onclick={startEditName}
					title="Click to rename"
					role="button"
					tabindex="0"
					onkeydown={(e) => e.key === 'Enter' && startEditName()}
				>
					{budget.name}
				</h1>
				<button
					onclick={startEditName}
					aria-label="Rename budget"
					style="
						width: 26px; height: 26px; display: flex; align-items: center; justify-content: center;
						border-radius: 6px; border: none; background: transparent; cursor: pointer;
						color: hsl(var(--muted-foreground)); flex-shrink: 0;
					"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--secondary))'; }}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
				>
					<Pencil size={14} />
				</button>
			{/if}

			<!-- Status stepper -->
			<StatusStepper status={budget.status as BudgetStatus} onchange={handleStatusPick} />

			<!-- Delete budget -->
			<ConfirmPopover message="Delete this budget and all its records?" onconfirm={handleDeleteBudget}>
				<button
					aria-label="Delete budget"
					style="
						width: 28px; height: 28px; display: flex; align-items: center; justify-content: center;
						border-radius: 6px; border: none; background: transparent;
						color: hsl(var(--muted-foreground)); cursor: pointer; flex-shrink: 0;
					"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.color = 'hsl(var(--destructive))'; (e.currentTarget as HTMLElement).style.background = 'hsl(var(--destructive) / 0.08)'; }}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.color = 'hsl(var(--muted-foreground))'; (e.currentTarget as HTMLElement).style.background = 'transparent'; }}
				>
					<Trash2 size={14} />
				</button>
			</ConfirmPopover>
		</div>

		{#if nameEdit.isOpen && nameEdit.error}
			<p role="alert" class="mb-2 pl-11 text-xs text-destructive">{nameEdit.error}</p>
		{/if}

		<!-- ── Date range caption ─────────────────────────────────────────────── -->
		<div style="padding-left: 44px; margin-bottom: 28px;">
			{#if datesEdit.isOpen}
				<div style="display: flex; align-items: center; gap: 8px; flex-wrap: wrap;">
					<input
						type="date"
						bind:value={datesEdit.draft.start}
						onkeydown={handleDatesKeydown}
						aria-label="Start date"
						aria-invalid={!!datesEdit.error}
						style="
							height: 28px; padding: 0 8px; font-size: 12px;
							border: 1px solid {datesEdit.error ? 'hsl(var(--destructive))' : 'hsl(var(--ring))'}; border-radius: 6px;
							background: hsl(var(--background)); color: hsl(var(--foreground));
							outline: none;
						"
					/>
					<span class="text-caption">–</span>
					<input
						type="date"
						bind:this={endDateInput}
						bind:value={datesEdit.draft.end}
						onkeydown={handleDatesKeydown}
						aria-label="End date"
						aria-invalid={!!datesEdit.error}
						style="
							height: 28px; padding: 0 8px; font-size: 12px;
							border: 1px solid {datesEdit.error ? 'hsl(var(--destructive))' : 'hsl(var(--ring))'}; border-radius: 6px;
							background: hsl(var(--background)); color: hsl(var(--foreground));
							outline: none;
						"
					/>
					<button
						onclick={() => datesEdit.cancel()}
						aria-label="Cancel dates"
						style="width:24px;height:24px;display:flex;align-items:center;justify-content:center;border-radius:5px;border:none;background:transparent;cursor:pointer;color:hsl(var(--muted-foreground));"
					><X size={12} /></button>
					<button
						onclick={saveDates}
						aria-label="Save dates"
						style="width:24px;height:24px;display:flex;align-items:center;justify-content:center;border-radius:5px;border:none;background:hsl(var(--secondary));cursor:pointer;"
					><Check size={12} /></button>
				</div>
				{#if datesEdit.error}
					<p role="alert" class="mt-1.5 text-xs text-destructive">{datesEdit.error}</p>
				{/if}
			{:else}
				<button
					onclick={startEditDates}
					aria-label="Edit dates"
					class="text-caption"
					style="
						background: none; border: none; cursor: pointer; padding: 0;
						display: inline-flex; align-items: center; gap: 5px;
						color: hsl(var(--muted-foreground));
					"
					title="Click to edit dates"
					onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.color = 'hsl(var(--foreground))'; }}
					onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.color = 'hsl(var(--muted-foreground))'; }}
				>
					{formatDate(budget.startDate, dateFormatStore.value)} – {formatDate(budget.endDate, dateFormatStore.value)}
					<Calendar size={11} />
				</button>
			{/if}
		</div>

		<!-- ── Notes ────────────────────────────────────────────────────────────── -->
		<div style="padding-left: 44px; margin-bottom: 28px;">
			<BudgetNotes
				value={budget.notes ?? ''}
				onsave={(notes) => budgetsStore.saveNotes(notes)}
			/>
		</div>

		<!-- ── Active tag filter ──────────────────────────────────────────────── -->
		{#if filtering}
			<BudgetTagFilterBar
				tags={activeTags}
				shownCount={matchedRecords.length}
				totalCount={budget.records.length}
				onremove={handleToggleTag}
				onclear={handleClearTagFilter}
			/>
		{/if}

		<!-- ── Done count and filter ──────────────────────────────────────────── -->
		{#if canTick && budget.records.length > 0}
			<DoneFilterBar
				total={inflowProgress.count + outflowProgress.count}
				open={inflowProgress.openCount + outflowProgress.openCount}
				{notDoneOnly}
				onchange={(value) => (notDoneOnly = value)}
			/>
		{/if}

		<!-- ── T-account columns ──────────────────────────────────────────────── -->
		<div style="display: flex; align-items: stretch;">
			<!-- Inflow column -->
			<div style="flex: 1; min-width: 0; padding-right: 14px;">
				<TAccountColumn
					type="inflow"
					records={visibleInflow}
					total={inflowProgress.total}
					fullTotal={totalInflow}
					{activeTagIds}
					filterTagNames={activeTagNames}
					ontoggletag={handleToggleTag}
					{editingId}
					draftRecord={draftType === 'inflow' ? draftRecord : null}
					onstartedit={handleStartEdit}
					onstopedit={handleStopEdit}
					onsave={handleSave}
					ondelete={handleDelete}
					onadd={() => handleAdd('inflow')}
					progress={canTick ? inflowProgress : undefined}
					ontoggledone={handleToggleDone}
				/>
			</div>

			<!-- Center divider (T-account stem) -->
			<div style="width: 1px; align-self: stretch; background: hsl(var(--border)); flex-shrink: 0;"></div>

			<!-- Outflow column -->
			<div style="flex: 1; min-width: 0; padding-left: 14px;">
				<TAccountColumn
					type="outflow"
					records={visibleOutflow}
					total={outflowProgress.total}
					fullTotal={totalOutflow}
					{activeTagIds}
					filterTagNames={activeTagNames}
					ontoggletag={handleToggleTag}
					{editingId}
					draftRecord={draftType === 'outflow' ? draftRecord : null}
					onstartedit={handleStartEdit}
					onstopedit={handleStopEdit}
					onsave={handleSave}
					ondelete={handleDelete}
					onadd={() => handleAdd('outflow')}
					progress={canTick ? outflowProgress : undefined}
					ontoggledone={handleToggleDone}
				/>
			</div>
		</div>

		<!-- ── Balance summary ────────────────────────────────────────────────── -->
		<div
			data-e2e="budget-balance-summary"
			style="
				margin-top: 16px; padding: 18px 22px;
				background: hsl(var(--card));
				border: 1px solid {balanceBalanced ? 'hsl(var(--inflow) / 0.45)' : balanceOver ? 'rgba(217,138,82,0.35)' : 'hsl(var(--border))'};
				border-radius: var(--radius); transition: border-color 0.25s;
			"
		>
			<div style="display: flex; align-items: center; gap: 12px; margin-bottom: 16px;">
				<div
					style="
						width: 30px; height: 30px; border-radius: 8px; flex-shrink: 0;
						display: flex; align-items: center; justify-content: center;
						background: {balanceEmpty ? 'hsl(var(--secondary))' : balanceBalanced ? 'hsl(var(--inflow) / 0.14)' : balanceOver ? 'rgba(217,138,82,0.15)' : 'rgba(224,160,46,0.15)'};
						color: {balanceAccent};
					"
				>
					{#if balanceEmpty}
						<Plus size={15} color={balanceAccent} />
					{:else if balanceBalanced}
						<Check size={15} color={balanceAccent} />
					{:else if balanceOver}
						<Upload size={15} color={balanceAccent} />
					{:else}
						<ArrowRight size={15} color={balanceAccent} />
					{/if}
				</div>

				<div style="flex: 1; min-width: 0;">
					<div
						data-e2e="budget-balance-state"
						style="
							font-size: 14px; font-weight: 600; line-height: 1.2;
							color: {balanceEmpty ? 'hsl(var(--muted-foreground))' : balanceAccent};
						"
					>
						{#if balanceEmpty}
							No records yet
						{:else if balanceBalanced}
							Balanced
						{:else if balanceOver}
							Over budget
						{:else}
							Needs allocating
						{/if}
					</div>
					<div
						data-e2e="budget-balance-hint"
						style="
							font-size: 12px; color: hsl(var(--muted-foreground));
							line-height: 1.3; margin-top: 2px;
						"
					>
						{#if balanceEmpty}
							Add income and spending to see if your budget balances.
						{:else if balanceBalanced}
							Every rupiah of income is allocated.
						{:else if balanceOver}
							Spending is {formatCurrency(balanceGap)} above income. Trim an outflow to rebalance.
						{:else}
							{formatCurrency(Math.abs(balanceGap))} of income is unspent. Add or grow an outflow to balance.
						{/if}
					</div>
				</div>

				<div style="text-align: right; flex-shrink: 0;">
					<div
						data-e2e="budget-balance-gap"
						style="
							font-size: 19px; font-weight: 600; font-variant-numeric: tabular-nums;
							letter-spacing: -0.02em; color: {balanceEmpty ? 'hsl(var(--muted-foreground))' : balanceAccent}; line-height: 1;
						"
					>
						{#if balanceEmpty}
							-
						{:else if balanceBalanced}
							{formatCurrency(0)}
						{:else}
							{balanceOver ? '- ' : '+ '}{formatCurrency(Math.abs(balanceGap))}
						{/if}
					</div>
					<div
						data-e2e="budget-balance-gap-label"
						style="
							font-size: 10.5px; font-weight: 500; text-transform: uppercase;
							letter-spacing: 0.06em; color: hsl(var(--muted-foreground)); margin-top: 5px;
						"
					>
						{balanceOver ? 'over' : balanceUnder ? 'unspent' : 'difference'}
					</div>
				</div>
			</div>

				<div data-e2e="budget-balance-track" style="position: relative; height: 12px;">
				<div style="position: absolute; inset: 0; border-radius: 9999px; overflow: hidden; display: flex;">
					<div
						data-e2e="budget-balance-needle"
						style="
							width: 44%;
							background: {balanceUnder && !balanceEmpty ? 'rgba(224,160,46,0.30)' : 'hsl(var(--secondary))'};
							transition: background 0.25s;
						"
					></div>
					<div
						style="
							width: 12%;
							background: {balanceBalanced ? 'hsl(var(--inflow) / 0.55)' : 'hsl(var(--inflow) / 0.20)'};
							transition: background 0.25s;
						"
					></div>
					<div
						style="
							width: 44%;
							background: {balanceOver ? 'rgba(217,138,82,0.28)' : 'hsl(var(--secondary))'};
							transition: background 0.25s;
						"
					></div>
				</div>
				<div
					style="
						position: absolute; top: -3px; bottom: -3px; left: 50%;
						width: 1px; background: hsl(var(--border)); transform: translateX(-0.5px);
					"
				></div>
				<div
					style="
						position: absolute; top: -3px; bottom: -3px; left: {balanceNeedlePct}%;
						transform: translateX(-50%); width: 5px; border-radius: 9999px;
						background: {balanceAccent};
						box-shadow: {balanceBalanced ? '0 0 0 4px hsl(var(--inflow) / 0.20)' : '0 0 0 3px hsl(var(--background))'};
						transition: left 0.35s cubic-bezier(0.22,1,0.36,1), background 0.25s, box-shadow 0.25s;
					"
				></div>
			</div>

			<div style="display: flex; justify-content: space-between; margin-top: 8px;">
				<span
					style="
						font-size: 11px; font-weight: {balanceUnder ? 600 : 500};
						color: {balanceUnder ? BAL_AMBER : 'hsl(var(--muted-foreground))'};
						transition: color 0.2s;
					"
				>
					Spend more
				</span>
				<span
					style="
						font-size: 11px; font-weight: {balanceBalanced ? 600 : 500};
						color: {balanceBalanced ? BAL_GREEN : 'hsl(var(--muted-foreground))'};
						transition: color 0.2s;
					"
				>
					Balanced
				</span>
				<span
					style="
						font-size: 11px; font-weight: {balanceOver ? 600 : 500};
						color: {balanceOver ? BAL_OVER : 'hsl(var(--muted-foreground))'};
						transition: color 0.2s;
					"
				>
					Over budget
				</span>
			</div>
		</div>

		<BudgetTagSummary records={budget.records} {activeTagIds} {matchedRecords} ontoggle={handleToggleTag} />
	{/if}
</div>

{#if confirmingClose}
	<CloseBudgetModal
		inflow={openInflow}
		outflow={openOutflow}
		oncancel={() => (confirmingClose = false)}
		onconfirm={() => handleStatusChange('closed')}
	/>
{/if}
