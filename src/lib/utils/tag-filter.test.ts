import { describe, it, expect } from 'vitest';
import type { Record as BudgetRec, Tag } from '$lib/types';
import { matchesTagFilter, toggleTagId, countDistinctTags } from './tag-filter';

const bills: Tag = { id: 1, name: 'bills', color: 'amber' };
const food: Tag = { id: 2, name: 'food', color: 'orange' };
const fun: Tag = { id: 3, name: 'fun', color: 'pink' };

function makeRecord(id: number, tags: Tag[]): BudgetRec {
	return { id, budgetId: 1, type: 'outflow', emoji: '📝', label: `r${id}`, amount: 1000, isAdjustment: false, isDone: false, tags };
}

describe('matchesTagFilter', () => {
	it('passes every record when no filter is active', () => {
		expect(matchesTagFilter(makeRecord(1, []), [])).toBe(true);
		expect(matchesTagFilter(makeRecord(2, [bills]), [])).toBe(true);
	});

	it('passes a record carrying every active tag', () => {
		const record = makeRecord(1, [bills, fun, food]);
		expect(matchesTagFilter(record, [fun.id])).toBe(true);
		expect(matchesTagFilter(record, [food.id, bills.id])).toBe(true);
	});

	it('rejects a record missing one of the active tags', () => {
		expect(matchesTagFilter(makeRecord(1, [bills, fun]), [bills.id, food.id])).toBe(false);
	});

	it('rejects a record carrying none of the active tags', () => {
		expect(matchesTagFilter(makeRecord(1, [food]), [bills.id, fun.id])).toBe(false);
	});

	it('rejects an untagged record while a filter is active', () => {
		expect(matchesTagFilter(makeRecord(1, []), [bills.id])).toBe(false);
	});
});

describe('toggleTagId', () => {
	it('appends a new tag at the end', () => {
		expect(toggleTagId([2], 1)).toEqual([2, 1]);
	});

	it('removes an already active tag and keeps the rest in order', () => {
		expect(toggleTagId([3, 1, 2], 1)).toEqual([3, 2]);
	});

	it('does not mutate the input', () => {
		const active = [1];
		toggleTagId(active, 2);
		expect(active).toEqual([1]);
	});
});

describe('countDistinctTags', () => {
	it('counts each tag once across records', () => {
		const records = [makeRecord(1, [bills, food]), makeRecord(2, [food]), makeRecord(3, [])];
		expect(countDistinctTags(records)).toBe(2);
	});

	it('returns 0 for no records', () => {
		expect(countDistinctTags([])).toBe(0);
	});
});
