import { singleFlight } from './open-edits';

interface InlineEditOptions<Draft> {
	/** Reason the draft can't be saved as typed, or an empty string when it can. */
	check: (draft: Draft) => string;
	/** Persists the draft. Rejects with the reason when it can't be saved. */
	persist: (draft: Draft) => Promise<unknown>;
}

/**
 * State of a small in-place editor, such as the budget name or its dates.
 *
 * `save` closes the editor only once the draft is stored. When it can't be stored the
 * editor stays open with what was typed, and `error` holds the reason to show beside it.
 */
export class InlineEdit<Draft extends object> {
	isOpen = $state(false);
	draft = $state() as Draft;
	error = $state('');
	private original: string;
	private options: InlineEditOptions<Draft>;

	constructor(empty: Draft, options: InlineEditOptions<Draft>) {
		this.draft = empty;
		this.original = JSON.stringify(empty);
		this.options = options;
	}

	open(saved: Draft) {
		this.draft = { ...saved };
		this.original = JSON.stringify(saved);
		this.error = '';
		this.isOpen = true;
	}

	cancel() {
		this.isOpen = false;
	}

	/** Save and close, or just close when nothing changed. False if it has to stay open. */
	save = singleFlight(async () => {
		const submitted = { ...this.draft };
		const submittedKey = JSON.stringify(submitted);
		if (submittedKey !== this.original) {
			this.error = this.options.check(submitted);
			if (this.error) return false;
			try {
				await this.options.persist(submitted);
			} catch (e) {
				this.error = `Not saved: ${e instanceof Error ? e.message : String(e)}`;
				return false;
			}
			// Text typed while the save was running still needs saving.
			this.original = submittedKey;
			if (this.isOpen && JSON.stringify(this.draft) !== submittedKey) return false;
		}
		this.error = '';
		this.isOpen = false;
		return true;
	});
}
