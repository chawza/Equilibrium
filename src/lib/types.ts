/**
 * TypeScript types matching the SQLite schema and Rust models.
 * These mirror the types that tauri-specta will generate in bindings.ts.
 */

export type BudgetStatus = 'plan' | 'active' | 'closed';
export type ColorKey =
	| 'red'
	| 'orange'
	| 'amber'
	| 'green'
	| 'teal'
	| 'blue'
	| 'indigo'
	| 'purple'
	| 'pink'
	| 'gray';
export type RecordType = 'inflow' | 'outflow';

/** Lightweight budget from list_budgets — no records, totals precomputed. */
export interface BudgetSummary {
	id: number;
	name: string;
	startDate: string;
	endDate: string;
	status: BudgetStatus;
	createdAt: string;
	/** All records of the budget, inflow and outflow. */
	recordCount: number;
	totalInflow: number;
	totalOutflow: number;
	/** Outflow records not marked done yet, and their sum. */
	openOutflowCount: number;
	openOutflow: number;
}

/** Full budget with records — from get_budget, stored in budgetsStore.current only. */
export interface Budget {
	id: number;
	name: string;
	startDate: string; // ISO "2026-06-01" — use formatDate() to display
	endDate: string;   // ISO "2026-06-30" — use formatDate() to display
	status: BudgetStatus;
	notes: string | null;
	createdAt: string;
	records: Record[];
}

export interface Record {
	id: number;
	budgetId: number;
	type: RecordType;
	emoji: string; // single emoji character
	label: string;
	amount: number; // integer Rupiah, no decimals
	notes?: string;
	/** True when this record was created while the budget was in "needs review" (active + past end_date). Immutable. */
	isAdjustment: boolean;
	/** Ticked by the user once the money was sent or received. Only shown while the budget is active. */
	isDone: boolean;
	tags: Tag[];
}

export interface Tag {
	id: number;
	name: string;
	color: ColorKey;
}
