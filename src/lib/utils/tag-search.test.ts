import { describe, it, expect } from 'vitest';
import { searchTags } from './tag-search';

const tags = ['fast food', 'food', 'food court', 'rent'].map((name, index) => ({ id: index + 1, name }));
const names = (query: string, attachedIds: number[] = []) =>
	searchTags(tags, attachedIds, query).map((tag) => tag.name);

describe('searchTags', () => {
	it('puts the exact name first, then names that start with the query', () => {
		expect(names('food')).toEqual(['food', 'food court', 'fast food']);
		expect(names('foo')).toEqual(['food', 'food court', 'fast food']);
	});

	it('leaves out attached tags', () => {
		expect(names('food', [2])).toEqual(['food court', 'fast food']);
	});

	it('keeps the given order without a query and finds nothing for an unknown name', () => {
		expect(names('')).toEqual(['fast food', 'food', 'food court', 'rent']);
		expect(names('travel')).toEqual([]);
	});
});
