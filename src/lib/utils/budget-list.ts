import type { BudgetSummary } from '$lib/types';
import { needsReview } from './format';

export const BUDGETS_PER_PAGE = 6;

export interface BudgetYearGroup {
	year: string;
	budgets: BudgetSummary[];
}

export interface BudgetPage {
	/** Requested page, clamped to the pages that exist. */
	page: number;
	pageCount: number;
	budgets: BudgetSummary[];
}

/** A budget belongs to the year it starts in, even when it ends in the next one. */
export function budgetYear(budget: Pick<BudgetSummary, 'startDate'>): string {
	return budget.startDate.slice(0, 4);
}

/** active (needs review) → active → plan → closed, unknown last. */
function statusRank(budget: BudgetSummary): number {
	if (budget.status === 'active') return needsReview(budget) ? 0 : 1;
	if (budget.status === 'plan') return 2;
	if (budget.status === 'closed') return 3;
	return 4;
}

/** Newest year first; inside a year by status, then id DESC. */
export function sortBudgets(budgets: readonly BudgetSummary[]): BudgetSummary[] {
	return [...budgets].sort(
		(a, b) =>
			budgetYear(b).localeCompare(budgetYear(a)) || statusRank(a) - statusRank(b) || b.id - a.id
	);
}

export function paginateBudgets(
	budgets: readonly BudgetSummary[],
	requestedPage: number
): BudgetPage {
	const pageCount = Math.max(1, Math.ceil(budgets.length / BUDGETS_PER_PAGE));
	const page = Math.min(Math.max(1, requestedPage), pageCount);
	const start = (page - 1) * BUDGETS_PER_PAGE;
	return { page, pageCount, budgets: budgets.slice(start, start + BUDGETS_PER_PAGE) };
}

/** Group already sorted budgets under their year, keeping the order. */
export function groupByYear(budgets: readonly BudgetSummary[]): BudgetYearGroup[] {
	const groups: BudgetYearGroup[] = [];
	for (const budget of budgets) {
		const year = budgetYear(budget);
		const lastGroup = groups.at(-1);
		if (lastGroup?.year === year) lastGroup.budgets.push(budget);
		else groups.push({ year, budgets: [budget] });
	}
	return groups;
}
