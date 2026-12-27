import type { Record as BudgetRec } from '$lib/types';

export interface ColumnProgress {
	count: number;
	total: number;
	/** Records not marked done yet, and their sum. */
	openCount: number;
	openTotal: number;
}

/** How far one column (inflow or outflow) is: what is there, and what is left to do. */
export function columnProgress(records: readonly Pick<BudgetRec, 'amount' | 'isDone'>[]): ColumnProgress {
	const open = records.filter((record) => !record.isDone);
	return {
		count: records.length,
		total: records.reduce((sum, record) => sum + record.amount, 0),
		openCount: open.length,
		openTotal: open.reduce((sum, record) => sum + record.amount, 0),
	};
}
