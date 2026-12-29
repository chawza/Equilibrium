import { describe, expect, it } from 'vitest';
import type { BudgetStatus, BudgetSummary } from '$lib/types';
import { DEFAULT_SCOPE, average, budgetsInScope, parseScope } from './stats-scope';

function makeBudget(id: number, startDate: string, status: BudgetStatus = 'closed'): BudgetSummary {
	return {
		id, name: `Budget ${id}`, startDate, endDate: startDate, status,
		createdAt: startDate, recordCount: 0, totalInflow: 0, totalOutflow: 0,
		openOutflowCount: 0, openOutflow: 0,
	};
}

const budgets = [
	makeBudget(1, '2026-09-01'),
	makeBudget(2, '2027-01-01', 'plan'),
	makeBudget(3, '2026-12-01', 'active'),
	makeBudget(4, '2026-10-01'),
	makeBudget(5, '2026-11-01'),
];
const idsFor = (scope: Partial<typeof DEFAULT_SCOPE>) =>
	budgetsInScope(budgets, { ...DEFAULT_SCOPE, ...scope }).map((budget) => budget.id);

describe('budgetsInScope', () => {
	it('takes the newest by start date and leaves plans out', () => {
		expect(idsFor({ range: 'last3' })).toEqual([3, 5, 4]);
	});

	it('counts plans when asked to', () => {
		expect(idsFor({ range: 'last3', includePlans: true })).toEqual([2, 3, 5]);
		expect(idsFor({ range: 'all', includePlans: true })).toEqual([2, 3, 5, 4, 1]);
	});

	it('takes what there is when there are fewer', () => {
		expect(idsFor({ range: 'last12' })).toEqual([3, 5, 4, 1]);
	});

	it('uses exactly the chosen budgets, plans included, and skips deleted ones', () => {
		expect(idsFor({ range: 'chosen', chosenIds: [1, 2, 99] })).toEqual([2, 1]);
	});
});

describe('parseScope', () => {
	it('falls back to the default for older or broken saved filters', () => {
		expect(parseScope(undefined)).toEqual(DEFAULT_SCOPE);
		expect(parseScope({ range: 'last99', includePlans: 'yes', chosenIds: ['1', 2] })).toEqual({
			range: 'last6', includePlans: false, chosenIds: [2],
		});
	});
});

describe('average', () => {
	it('rounds to whole Rupiah and is 0 without budgets', () => {
		expect(average(100, 3)).toBe(33);
		expect(average(100, 0)).toBe(0);
	});
});
