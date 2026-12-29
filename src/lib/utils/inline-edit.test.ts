import { afterEach, describe, expect, it, vi } from 'vitest';
import { InlineEdit } from './inline-edit.svelte';
import { registerOpenEdit, saveOpenEdits } from './open-edits';

const saved = { start: '2026-12-01', end: '2026-12-31' };
let unregister = () => {};

/** An open dates editor, registered the way the budget page does it. */
function openDates(persist: (draft: typeof saved) => Promise<unknown>) {
	const edit = new InlineEdit(
		{ start: '', end: '' },
		{ check: (draft) => (draft.start && draft.end ? '' : 'Enter both dates.'), persist }
	);
	edit.open(saved);
	unregister = registerOpenEdit('header', edit.save);
	return edit;
}

afterEach(() => unregister());

describe('inline edit', () => {
	it('is saved and closed when the page is left', async () => {
		const persist = vi.fn(async () => {});
		const edit = openDates(persist);
		edit.draft.end = '2027-01-15';

		expect(await saveOpenEdits()).toBe(true);
		expect(persist).toHaveBeenCalledWith({ start: '2026-12-01', end: '2027-01-15' });
		expect(edit.isOpen).toBe(false);
	});

	it('stays open with the typed values and the reason when the save is rejected', async () => {
		const edit = openDates(async () => {
			throw new Error('end date must not be before start date');
		});
		edit.draft.end = '2026-11-01';

		expect(await saveOpenEdits()).toBe(false);
		expect(edit.isOpen).toBe(true);
		expect(edit.draft).toEqual({ start: '2026-12-01', end: '2026-11-01' });
		expect(edit.error).toBe('Not saved: end date must not be before start date');
	});

	it('stays open without saving when a value is missing', async () => {
		const persist = vi.fn(async () => {});
		const edit = openDates(persist);
		edit.draft.end = '';

		expect(await saveOpenEdits()).toBe(false);
		expect(persist).not.toHaveBeenCalled();
		expect(edit.error).toBe('Enter both dates.');
	});

	it('closes without saving when nothing changed', async () => {
		const persist = vi.fn(async () => {});
		const edit = openDates(persist);

		expect(await saveOpenEdits()).toBe(true);
		expect(persist).not.toHaveBeenCalled();
		expect(edit.isOpen).toBe(false);
	});

	it('drops the draft and the error on cancel', async () => {
		const persist = vi.fn(async () => {
			throw new Error('rejected');
		});
		const edit = openDates(persist);
		edit.draft.end = '2026-11-01';
		await edit.save();
		edit.cancel();
		expect(edit.isOpen).toBe(false);

		edit.open(saved);
		expect(edit.draft).toEqual(saved);
		expect(edit.error).toBe('');
		expect(persist).toHaveBeenCalledOnce();
	});

	it('stays open when more was typed while saving', async () => {
		let finish = () => {};
		const persist = vi.fn(() => new Promise<void>((resolve) => (finish = resolve)));
		const edit = openDates(persist);
		edit.draft.end = '2027-01-15';
		const saving = edit.save();
		edit.draft.end = '2027-01-16';
		finish();

		expect(await saving).toBe(false);
		expect(edit.isOpen).toBe(true);
	});
});
