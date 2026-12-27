import { describe, expect, it } from 'vitest';
import { columnProgress } from './done-records';

describe('columnProgress', () => {
	it('counts and sums the records that are not done', () => {
		const records = [
			{ amount: 100, isDone: true },
			{ amount: 200, isDone: false },
			{ amount: 300, isDone: false },
		];
		expect(columnProgress(records)).toEqual({ count: 3, total: 600, openCount: 2, openTotal: 500 });
	});

	it('is all zero without records', () => {
		expect(columnProgress([])).toEqual({ count: 0, total: 0, openCount: 0, openTotal: 0 });
	});
});
