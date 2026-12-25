import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { BudgetDetail } from '$lib/bindings';

// In-memory stand-in for the budgets table. Like the real `update_budget`
// command, it overwrites every column, including notes.
const { rows, commands } = vi.hoisted(() => {
	const rows = new Map<number, BudgetDetail>();
	const ok = (id: number) => ({ status: 'ok' as const, data: { ...rows.get(id)! } });
	return {
		rows,
		commands: {
			getBudget: async (id: number) => ok(id),
			updateBudget: async (
				id: number,
				name: string,
				startDate: string,
				endDate: string,
				status: string,
				notes: string | null
			) => {
				rows.set(id, { ...rows.get(id)!, name, startDate, endDate, status, notes });
				return ok(id);
			},
		},
	};
});

vi.mock('$lib/bindings', () => ({ commands }));

import { budgetsStore } from './budgets.svelte';

const NOTE = 'Save for the trip';

function seedBudget(id: number, notes: string | null) {
	rows.set(id, {
		id,
		name: 'June 2026',
		startDate: '2026-06-01',
		endDate: '2026-06-30',
		status: 'plan',
		notes,
		createdAt: '2026-06-01',
		records: [],
	});
}

describe('budgetsStore notes', () => {
	beforeEach(async () => {
		rows.clear();
		seedBudget(1, NOTE);
		seedBudget(2, 'Another note');
		await budgetsStore.loadOne(1);
	});

	it.each([
		['renaming', 'July 2026', '2026-06-01', '2026-06-30', 'plan'],
		['changing the dates', 'June 2026', '2026-06-05', '2026-07-05', 'plan'],
		['changing the status', 'June 2026', '2026-06-01', '2026-06-30', 'closed'],
	])('keeps the note when %s', async (_action, name, startDate, endDate, status) => {
		await budgetsStore.updateMeta(1, name, startDate, endDate, status);

		expect(rows.get(1)).toMatchObject({ name, startDate, endDate, status, notes: NOTE });
		expect(budgetsStore.current?.notes).toBe(NOTE);
	});

	it('keeps the latest note after it was edited', async () => {
		await budgetsStore.saveNotes('Edited note');
		await budgetsStore.updateMeta(1, 'July 2026', '2026-06-01', '2026-06-30', 'plan');

		expect(rows.get(1)?.notes).toBe('Edited note');
	});

	it('keeps the note of a budget that is not open', async () => {
		await budgetsStore.updateMeta(2, 'Renamed', '2026-06-01', '2026-06-30', 'plan');

		expect(rows.get(2)).toMatchObject({ name: 'Renamed', notes: 'Another note' });
		expect(budgetsStore.current?.id).toBe(1);
	});

	it('still clears the note when it is emptied on purpose', async () => {
		await budgetsStore.saveNotes('');

		expect(rows.get(1)?.notes).toBeNull();
	});
});
