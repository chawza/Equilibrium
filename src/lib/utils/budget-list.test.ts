import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import type { BudgetStatus, BudgetSummary } from '$lib/types';
import { budgetYear, sortBudgets, paginateBudgets, groupByYear } from './budget-list';

function makeBudget(
	id: number,
	startDate: string,
	endDate: string,
	status: BudgetStatus = 'closed'
): BudgetSummary {
	return {
		id, name: `Budget ${id}`, startDate, endDate, status,
		createdAt: startDate, recordCount: 0, totalInflow: 0, totalOutflow: 0,
		openOutflowCount: 0,
		openOutflow: 0,
	};
}

function makeBudgets(count: number): BudgetSummary[] {
	return Array.from({ length: count }, (_, index) =>
		makeBudget(index + 1, '2026-01-01', '2026-01-31')
	);
}

const idsOf = (budgets: BudgetSummary[]) => budgets.map((budget) => budget.id);

beforeEach(() => {
	vi.useFakeTimers();
	vi.setSystemTime(new Date(2026, 11, 25));
});
afterEach(() => {
	vi.useRealTimers();
});

describe('budgetYear', () => {
	it('uses the start date when a budget spans two years', () => {
		expect(budgetYear({ startDate: '2025-12-15' })).toBe('2025');
	});
});

describe('sortBudgets', () => {
	it('puts the newest year first, whatever the status', () => {
		const needsReview = makeBudget(1, '2026-11-01', '2026-11-30', 'active');
		const planned = makeBudget(2, '2027-01-01', '2027-01-31', 'plan');
		expect(idsOf(sortBudgets([needsReview, planned]))).toEqual([2, 1]);
	});

	it('sorts by status, then newest id, inside a year', () => {
		const budgets = [
			makeBudget(1, '2026-01-01', '2026-01-31', 'closed'),
			makeBudget(2, '2026-02-01', '2026-02-28', 'closed'),
			makeBudget(3, '2026-12-30', '2026-12-31', 'plan'),
			makeBudget(4, '2026-12-01', '2026-12-31', 'active'),
			makeBudget(5, '2026-11-01', '2026-11-30', 'active'),
		];
		expect(idsOf(sortBudgets(budgets))).toEqual([5, 4, 3, 2, 1]);
	});
});

describe('paginateBudgets', () => {
	it('keeps 6 budgets on one page and moves the 7th to a second', () => {
		expect(paginateBudgets(makeBudgets(6), 1).pageCount).toBe(1);
		const secondPage = paginateBudgets(makeBudgets(7), 2);
		expect(secondPage.pageCount).toBe(2);
		expect(idsOf(secondPage.budgets)).toEqual([7]);
	});

	it('clamps a page that no longer exists', () => {
		expect(paginateBudgets(makeBudgets(6), 2).page).toBe(1);
		expect(paginateBudgets(makeBudgets(6), 0).page).toBe(1);
	});

	it('returns one empty page for an empty list', () => {
		expect(paginateBudgets([], 1)).toEqual({ page: 1, pageCount: 1, budgets: [] });
	});
});

describe('groupByYear', () => {
	it('starts a group whenever the year changes and keeps the order', () => {
		const groups = groupByYear([
			makeBudget(3, '2027-01-01', '2027-01-31'),
			makeBudget(2, '2026-12-01', '2026-12-31'),
			makeBudget(1, '2026-11-01', '2026-11-30'),
		]);
		expect(groups.map((group) => [group.year, idsOf(group.budgets)])).toEqual([
			['2027', [3]],
			['2026', [2, 1]],
		]);
	});
});
