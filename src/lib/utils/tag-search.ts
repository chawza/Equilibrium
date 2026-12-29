import type { Tag } from '$lib/types';

/**
 * Tags to offer for a search in the tag editor: not attached yet and matching the query,
 * best match first (the exact name, then names that start with the query, then the rest).
 */
export function searchTags<T extends Pick<Tag, 'id' | 'name'>>(
	allTags: T[],
	attachedIds: number[],
	query: string
): T[] {
	const rank = (tag: T) => (tag.name === query ? 0 : tag.name.startsWith(query) ? 1 : 2);
	return allTags
		.filter((tag) => !attachedIds.includes(tag.id) && tag.name.includes(query))
		.sort((left, right) => rank(left) - rank(right));
}
