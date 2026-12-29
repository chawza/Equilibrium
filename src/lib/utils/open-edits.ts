/**
 * Editors on the page that may hold text the user hasn't saved yet.
 *
 * An editor registers a save function while it is open. Before the page closes an
 * editor on the user's behalf (switching records, leaving the page), it calls
 * `saveOpenEdits` so typed text is saved instead of silently dropped.
 */

/** Saves the editor. Resolves false when it can't be saved and must stay open. */
export type SaveEdit = () => Promise<boolean>;

export type EditKind = 'note' | 'record' | 'header';

const openEdits = new Map<SaveEdit, EditKind>();

/** Register an open editor. Returns the function that unregisters it. */
export function registerOpenEdit(kind: EditKind, save: SaveEdit): () => void {
	openEdits.set(save, kind);
	return () => {
		openEdits.delete(save);
	};
}

export function hasOpenEdits(): boolean {
	return openEdits.size > 0;
}

/** Save the open editors (all, or one kind), one at a time. False if any has to stay open. */
export async function saveOpenEdits(onlyKind?: EditKind): Promise<boolean> {
	let allSaved = true;
	for (const [save, kind] of [...openEdits]) {
		if (onlyKind && kind !== onlyKind) continue;
		if (!(await save())) allSaved = false;
	}
	return allSaved;
}

/** Share one run between overlapping calls, so an editor is never saved twice at once. */
export function singleFlight(run: SaveEdit): SaveEdit {
	let running: Promise<boolean> | null = null;
	return () => {
		running ??= run().finally(() => {
			running = null;
		});
		return running;
	};
}
