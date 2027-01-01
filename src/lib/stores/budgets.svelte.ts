import { commands, type BudgetDetail, type BudgetRecord, type BudgetSummary as BindingsSummary } from '$lib/bindings';
import type { Budget, BudgetSummary, Record as BudgetRec, Tag } from '$lib/types';
import { columnProgress } from '$lib/utils/done-records';
import { unwrap } from '$lib/utils/ipc';

// Re-export types consumers need
export type { Budget, BudgetSummary };

// Cast BudgetSummary from bindings (status: string) → BudgetSummary (status: BudgetStatus)
function asSummary(entry: BindingsSummary): BudgetSummary {
	return entry as unknown as BudgetSummary;
}

// Cast BudgetDetail (status: string) → Budget (status: BudgetStatus) for better typing.
function asBudget(entry: BudgetDetail): Budget {
	return entry as unknown as Budget;
}

// Cast a BudgetRecord (from bindings, type: string, tags: BudgetTag[]) → BudgetRec
function asRecord(entry: BudgetRecord): BudgetRec {
	return {
		id: entry.id,
		budgetId: entry.budgetId,
		type: entry.type as BudgetRec['type'],
		emoji: entry.emoji,
		label: entry.label,
		amount: entry.amount,
		notes: entry.notes ?? undefined,
		isAdjustment: entry.isAdjustment,
		isDone: entry.isDone,
		tags: entry.tags as Tag[],
	};
}

/** The totals a list entry shows, from the budget's records. Matches `list_budgets` in Rust. */
function summaryTotals(records: readonly BudgetRec[]) {
	const inflow = columnProgress(records.filter((record) => record.type === 'inflow'));
	const outflow = columnProgress(records.filter((record) => record.type === 'outflow'));
	return {
		recordCount: records.length,
		totalInflow: inflow.total,
		totalOutflow: outflow.total,
		openOutflowCount: outflow.openCount,
		openOutflow: outflow.openTotal,
	};
}

class BudgetsStore {
	/** Lightweight summaries — no records. Totals precomputed from SQL. */
	list = $state<BudgetSummary[]>([]);
	loading = $state(false);
	/** Page of the budget list, kept here so Back from a budget returns to the same page. */
	listPage = $state(1);
	listFilterStart = $state('');
	listFilterEnd = $state('');
	error = $state<string | null>(null);

	/** Full budget with records — one at a time, only for the open Budget Form. */
	current = $state<Budget | null>(null);
	loadingCurrent = $state(false);
	currentError = $state<string | null>(null);

	async load() {
		this.loading = true;
		this.error = null;
		try {
			this.list = unwrap(await commands.listBudgets()).map(asSummary);
		} catch (e) {
			this.error = String(e);
		} finally {
			this.loading = false;
		}
	}

	async loadOne(id: number) {
		this.loadingCurrent = true;
		this.currentError = null;
		try {
			this.current = asBudget(unwrap(await commands.getBudget(id)));
		} catch (e) {
			this.currentError = String(e);
		} finally {
			this.loadingCurrent = false;
		}
	}

	/** After a record mutation on current, recompute list-entry totals from in-memory records. */
	private _syncSummaryTotals() {
		if (!this.current) return;
		const { id, records } = this.current;
		this.list = this.list.map((budget) =>
			budget.id === id ? { ...budget, ...summaryTotals(records) } : budget
		);
	}

	async create(name: string, startDate: string, endDate: string, notes?: string | null): Promise<Budget> {
		const detail = asBudget(unwrap(await commands.createBudget(name, startDate, endDate, notes ?? null)));
		// Add a summary entry at the front of the list (totals start at 0)
		const summary: BudgetSummary = {
			id: detail.id,
			name: detail.name,
			startDate: detail.startDate,
			endDate: detail.endDate,
			status: detail.status,
			createdAt: detail.createdAt,
			...summaryTotals([]),
		};
		this.list = [summary, ...this.list];
		return detail;
	}

	// ── Budget-level mutations ──────────────────────────────────────────────────

	/** Clone a budget's records into a new `plan` budget then expose it via the list. */
	async duplicate(
		sourceId: number,
		name: string,
		startDate: string,
		endDate: string,
	): Promise<Budget> {
		const detail = asBudget(unwrap(await commands.duplicateBudget(sourceId, name, startDate, endDate)));
		const summary: BudgetSummary = {
			id: detail.id,
			name: detail.name,
			startDate: detail.startDate,
			endDate: detail.endDate,
			status: detail.status,
			createdAt: detail.createdAt,
			...summaryTotals(detail.records),
		};
		this.list = [summary, ...this.list];
		return detail;
	}

	async delete(id: number): Promise<void> {
		unwrap(await commands.deleteBudget(id));
		this.list = this.list.filter((budget) => budget.id !== id);
		if (this.current?.id === id) this.current = null;
	}

	/** Update name, dates and status. `update_budget` overwrites every column, so the
	 *  budget's existing note is passed back unchanged; use `saveNotes` to edit it. */
	async updateMeta(
		id: number,
		name: string,
		startDate: string,
		endDate: string,
		status: string
	): Promise<Budget> {
		const notes =
			this.current?.id === id ? this.current.notes : unwrap(await commands.getBudget(id)).notes;
		const detail = asBudget(
			unwrap(await commands.updateBudget(id, name, startDate, endDate, status, notes))
		);
		// Update current (keep its records)
		if (this.current?.id === id) {
			this.current = { ...detail, records: this.current.records };
		}
		// Update the matching summary entry (preserve totals)
		this.list = this.list.map((budget) =>
			budget.id === id
				? {
					...budget,
					name: detail.name,
					startDate: detail.startDate,
					endDate: detail.endDate,
					status: detail.status,
				  }
				: budget
		);
		return detail;
	}

	/** Save only the notes field for the currently open budget, without requiring the caller
	 *  to re-supply name/dates/status. Throws when the note is rejected. */
	async saveNotes(notes: string): Promise<void> {
		const budget = this.current;
		if (!budget) return;
		const detail = asBudget(
			unwrap(
				await commands.updateBudget(
					budget.id, budget.name, budget.startDate, budget.endDate, budget.status, notes || null
				)
			)
		);
		// Keep the records as they are now: one may have been saved in the meantime.
		if (this.current?.id === budget.id) {
			this.current = { ...detail, records: this.current.records };
		}
	}

	// ── Record mutations ────────────────────────────────────────────────────────

	private _replaceRecord(rec: BudgetRec) {
		if (!this.current) return;
		this.current = {
			...this.current,
			records: this.current.records.map((record) => (record.id === rec.id ? rec : record)),
		};
	}

	async addRecord(
		budgetId: number,
		type: 'inflow' | 'outflow',
		emoji: string,
		label: string,
		amount: number,
		notes: string | null
	): Promise<BudgetRec> {
		const rec = asRecord(
			unwrap(await commands.createRecord(budgetId, type, emoji, label, amount, notes))
		);
		if (this.current?.id === budgetId) {
			this.current = {
				...this.current,
				records: [...this.current.records, rec],
			};
			this._syncSummaryTotals();
		}
		return rec;
	}

	async editRecord(
		id: number,
		emoji: string,
		label: string,
		amount: number,
		notes: string | null
	): Promise<BudgetRec> {
		const rec = asRecord(unwrap(await commands.updateRecord(id, emoji, label, amount, notes)));
		this._replaceRecord(rec);
		this._syncSummaryTotals();
		return rec;
	}

	async removeRecord(id: number): Promise<void> {
		unwrap(await commands.deleteRecord(id));
		if (!this.current) return;
		this.current = {
			...this.current,
			records: this.current.records.filter((record) => record.id !== id),
		};
		this._syncSummaryTotals();
	}

	async setRecordDone(recordId: number, isDone: boolean): Promise<void> {
		const rec = asRecord(unwrap(await commands.setRecordDone(recordId, isDone)));
		this._replaceRecord(rec);
		this._syncSummaryTotals();
	}

	async setRecordTags(recordId: number, tagIds: number[]): Promise<BudgetRec> {
		const rec = asRecord(unwrap(await commands.setRecordTags(recordId, tagIds)));
		this._replaceRecord(rec);
		// Tag changes don't affect totals, but keep in sync for consistency
		this._syncSummaryTotals();
		return rec;
	}
}

export const budgetsStore = new BudgetsStore();
