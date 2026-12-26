import { describe, expect, it, vi } from 'vitest';
import { hasOpenEdits, registerOpenEdit, saveOpenEdits, singleFlight } from './open-edits';

describe('open edits', () => {
	it('saves every open editor and reports one that has to stay open', async () => {
		const saveNote = vi.fn(async () => false);
		const saveRecord = vi.fn(async () => true);
		const closeNote = registerOpenEdit('note', saveNote);
		const closeRecord = registerOpenEdit('record', saveRecord);

		expect(await saveOpenEdits('record')).toBe(true);
		expect(saveNote).not.toHaveBeenCalled();
		saveRecord.mockClear();

		expect(await saveOpenEdits()).toBe(false);
		expect(saveNote).toHaveBeenCalledOnce();
		expect(saveRecord).toHaveBeenCalledOnce();

		closeNote();
		expect(await saveOpenEdits()).toBe(true);
		closeRecord();
		expect(hasOpenEdits()).toBe(false);
	});

	it('runs overlapping saves once', async () => {
		const save = vi.fn(async () => true);
		const saveOnce = singleFlight(save);

		await Promise.all([saveOnce(), saveOnce()]);
		expect(save).toHaveBeenCalledOnce();

		await saveOnce();
		expect(save).toHaveBeenCalledTimes(2);
	});
});
