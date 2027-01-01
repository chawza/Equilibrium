import { formatCurrency } from './format';

const MAX_RECORD_AMOUNT = 2_147_483_646;

export function checkRecord(label: string, amount: number) {
	const labelInvalid = !label.trim();
	const amountProblem =
		amount <= 0 ? 'an amount above 0'
		: amount > MAX_RECORD_AMOUNT ? `an amount up to ${formatCurrency(MAX_RECORD_AMOUNT)}`
		: null;
	const problems = [labelInvalid ? 'a label' : null, amountProblem].filter(
		(problem) => problem !== null
	);
	return {
		labelInvalid,
		amountInvalid: amountProblem !== null,
		message: problems.length > 0 ? `Enter ${problems.join(' and ')}.` : '',
	};
}
