import { describe, expect, it } from 'vitest';
import { applyPreviewChoices } from './csv-import';

const groups = [
	{
		budget: 'March 2027',
		records: [
			{ label: 'Duplicate', type: 'outflow' },
			{ label: 'Refund', type: 'outflow' },
			{ label: 'Rent', type: 'outflow' },
		],
	},
	{ budget: 'April 2027', records: [{ label: 'Salary', type: 'inflow' }] },
];

describe('applyPreviewChoices', () => {
	it('switches the chosen record when an earlier one is declined', () => {
		const [march] = applyPreviewChoices(groups, { '0-0': true }, { '0-1': 'inflow' });

		expect(march.records).toEqual([
			{ label: 'Refund', type: 'inflow' },
			{ label: 'Rent', type: 'outflow' },
		]);
	});

	it('leaves out a budget whose records are all declined', () => {
		const accepted = applyPreviewChoices(groups, { '1-0': true }, {});

		expect(accepted.map((group) => group.budget)).toEqual(['March 2027']);
	});

	it('keeps a budget that has no records in the file', () => {
		const accepted = applyPreviewChoices([...groups, { budget: 'May 2027', records: [] }], {}, {});

		expect(accepted.map((group) => group.budget)).toEqual(['March 2027', 'April 2027', 'May 2027']);
	});
});
