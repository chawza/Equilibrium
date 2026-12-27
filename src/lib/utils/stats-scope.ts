import type { BudgetSummary } from '$lib/types';

/** Which budgets the Stats page covers: every one, the newest few, or a hand-picked set. */
export type BudgetRange = 'all' | 'last3' | 'last6' | 'last12' | 'chosen';

export interface BudgetScope {
	range: BudgetRange;
	/** Count plan budgets too. Not used for a hand-picked set. */
	includePlans: boolean;
	chosenIds: number[];
}

export const BUDGET_RANGES: { key: BudgetRange; label: string }[] = [
	{ key: 'all', label: 'All' },
	{ key: 'last3', label: 'Last 3' },
	{ key: 'last6', label: 'Last 6' },
	{ key: 'last12', label: 'Last 12' },
	{ key: 'chosen', label: 'Choose…' },
];

const RANGE_SIZE: Partial<Record<BudgetRange, number>> = { last3: 3, last6: 6, last12: 12 };

export const DEFAULT_SCOPE: BudgetScope = { range: 'last6', includePlans: false, chosenIds: [] };

/** Reads a saved scope, falling back to the default for anything missing or unknown. */
export function parseScope(raw: unknown): BudgetScope {
	if (!raw || typeof raw !== 'object') return { ...DEFAULT_SCOPE };
	const saved = raw as Partial<Record<keyof BudgetScope, unknown>>;
	return {
		range: BUDGET_RANGES.find(({ key }) => key === saved.range)?.key ?? DEFAULT_SCOPE.range,
		includePlans: saved.includePlans === true,
		chosenIds: Array.isArray(saved.chosenIds)
			? saved.chosenIds.filter((id): id is number => typeof id === 'number')
			: [],
	};
}

/** Newest first by start date, whatever the status. */
export function newestFirst(budgets: readonly BudgetSummary[]): BudgetSummary[] {
	return [...budgets].sort((a, b) => b.startDate.localeCompare(a.startDate) || b.id - a.id);
}

/** The budgets a scope covers, newest first. Chosen budgets that no longer exist are dropped. */
export function budgetsInScope(
	budgets: readonly BudgetSummary[],
	scope: BudgetScope
): BudgetSummary[] {
	const sorted = newestFirst(budgets);
	if (scope.range === 'chosen') {
		return sorted.filter((budget) => scope.chosenIds.includes(budget.id));
	}
	const usable = sorted.filter((budget) => scope.includePlans || budget.status !== 'plan');
	return usable.slice(0, RANGE_SIZE[scope.range]);
}

/** Caption for the page header, e.g. "Last 6 · 6 budgets". */
export function scopeLabel(range: BudgetRange): string {
	if (range === 'all') return 'All budgets';
	if (range === 'chosen') return 'Chosen budgets';
	return BUDGET_RANGES.find(({ key }) => key === range)!.label;
}

export function average(total: number, count: number): number {
	return count > 0 ? Math.round(total / count) : 0;
}

export function countOf(count: number, noun: string): string {
	return `${count} ${noun}${count === 1 ? '' : 's'}`;
}
