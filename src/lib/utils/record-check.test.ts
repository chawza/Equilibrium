import { describe, it, expect } from 'vitest';
import { parseAmount } from './format';
import { checkRecord } from './record-check';

describe('checkRecord', () => {
	it('accepts an amount at the limit', () => {
		expect(checkRecord('Rent', 2_147_483_646)).toEqual({
			labelInvalid: false,
			amountInvalid: false,
			message: '',
		});
	});

	it('rejects an amount one above the limit', () => {
		expect(checkRecord('Rent', 2_147_483_647)).toEqual({
			labelInvalid: false,
			amountInvalid: true,
			message: 'Enter an amount up to Rp 2.147.483.646.',
		});
	});

	it('rejects an amount with far too many digits', () => {
		expect(checkRecord('Rent', parseAmount('9'.repeat(400))).amountInvalid).toBe(true);
	});

	it('names both problems when the label is missing too', () => {
		expect(checkRecord('  ', 2_147_483_647).message).toBe(
			'Enter a label and an amount up to Rp 2.147.483.646.'
		);
		expect(checkRecord('', 0).message).toBe('Enter a label and an amount above 0.');
	});

	it('keeps the messages for a missing label or amount', () => {
		expect(checkRecord('', 5_000).message).toBe('Enter a label.');
		expect(checkRecord('Rent', 0).message).toBe('Enter an amount above 0.');
	});
});
