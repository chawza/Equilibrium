import type { Record as BudgetRec } from '$lib/types';

/** A record passes when no filter is active, or it carries every active tag (AND match). */
export function matchesTagFilter(record: BudgetRec, activeTagIds: readonly number[]): boolean {
	if (activeTagIds.length === 0) return true;
	return activeTagIds.every((tagId) => record.tags.some((tag) => tag.id === tagId));
}

/** Add the tag if absent, remove it if present. Selection order is preserved for the filter bar. */
export function toggleTagId(activeTagIds: readonly number[], tagId: number): number[] {
	return activeTagIds.includes(tagId)
		? activeTagIds.filter((id) => id !== tagId)
		: [...activeTagIds, tagId];
}

export function countDistinctTags(records: readonly BudgetRec[]): number {
	return new Set(records.flatMap((record) => record.tags.map((tag) => tag.id))).size;
}
