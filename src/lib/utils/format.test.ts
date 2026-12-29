import { describe, it, expect, vi, afterEach } from 'vitest';
import type { Budget } from '$lib/types';
import {
	formatCurrency,
	needsReview,
	shouldAutoActivate,
	daysOverdue,
	parseAmount,
	groupDigits,
	regroupAmount,
	formatDate,
	backupFileName,
} from './format';

// ── formatCurrency ────────────────────────────────────────────────────────────

describe('formatCurrency', () => {
	it('formats thousands with dots', () => {
		expect(formatCurrency(1_000_000)).toBe('Rp 1.000.000');
		expect(formatCurrency(5_000)).toBe('Rp 5.000');
		expect(formatCurrency(500)).toBe('Rp 500');
	});

	it('strips the sign for negative amounts', () => {
		expect(formatCurrency(-5_000)).toBe('Rp 5.000');
		expect(formatCurrency(-1_000_000)).toBe('Rp 1.000.000');
	});

	it('handles zero', () => {
		expect(formatCurrency(0)).toBe('Rp 0');
	});

	it('handles large amounts', () => {
		expect(formatCurrency(1_234_567_890)).toBe('Rp 1.234.567.890');
	});
});

// ── regroupAmount ─────────────────────────────────────────────────────────────

describe('regroupAmount', () => {
	it('keeps the cursor beside the digit that was just typed', () => {
		// 1.900.000 with the 9 deleted, then a 7 typed in its place
		expect(regroupAmount('1.00.000', 2)).toEqual({ value: '100.000', cursor: 1 });
		expect(regroupAmount('1700.000', 2)).toEqual({ value: '1.700.000', cursor: 3 });
	});

	it('keeps the cursor at the end while typing a new amount', () => {
		expect(regroupAmount('1.9000', 6)).toEqual({ value: '19.000', cursor: 6 });
	});

	it('keeps the cursor at the start and drops anything that is not a digit', () => {
		expect(regroupAmount('.900.000', 0)).toEqual({ value: '900.000', cursor: 0 });
		expect(regroupAmount('a', 1)).toEqual({ value: '', cursor: 0 });
	});

	it('moves past a dot instead of getting stuck on it', () => {
		// Backspace right after the dot, then Delete right before it
		expect(regroupAmount('1900.000', 1)).toEqual({ value: '1.900.000', cursor: 1 });
		expect(regroupAmount('1900.000', 1, true)).toEqual({ value: '1.900.000', cursor: 2 });
	});
});

// ── parseAmount ───────────────────────────────────────────────────────────────

describe('parseAmount', () => {
	it('parses plain integers', () => {
		expect(parseAmount('5000')).toBe(5000);
		expect(parseAmount('1000000')).toBe(1_000_000);
	});

	it('strips dot separators', () => {
		expect(parseAmount('5.000')).toBe(5000);
		expect(parseAmount('1.000.000')).toBe(1_000_000);
	});

	it('strips "Rp " prefix', () => {
		expect(parseAmount('Rp 5.000')).toBe(5000);
	});

	it('returns 0 for empty or non-digit strings', () => {
		expect(parseAmount('')).toBe(0);
		expect(parseAmount('abc')).toBe(0);
		expect(parseAmount('---')).toBe(0);
	});
});

// ── groupDigits ───────────────────────────────────────────────────────────────

describe('groupDigits', () => {
	it('adds dot separators', () => {
		expect(groupDigits('5000')).toBe('5.000');
		expect(groupDigits('1000000')).toBe('1.000.000');
	});

	it('strips non-digit characters first', () => {
		expect(groupDigits('5.000')).toBe('5.000');
		expect(groupDigits('Rp 5000')).toBe('5.000');
	});

	it('handles small numbers without separators', () => {
		expect(groupDigits('500')).toBe('500');
		expect(groupDigits('50')).toBe('50');
	});

	it('handles empty string', () => {
		expect(groupDigits('')).toBe('');
	});
});

// ── formatDate ───────────────────────────────────────────────────────────────

describe('formatDate', () => {
	it('converts ISO date to display format', () => {
		expect(formatDate('2026-06-01')).toBe('Jun 1, 2026');
		expect(formatDate('2026-01-15')).toBe('Jan 15, 2026');
		expect(formatDate('2025-12-31')).toBe('Dec 31, 2025');
	});

	it('returns empty string for empty input', () => {
		expect(formatDate('')).toBe('');
	});

	it('returns empty string for malformed input', () => {
		expect(formatDate('not-a-date')).toBe('');
		expect(formatDate('2026-13-01')).toBe(''); // month out of range
	});
});

// ── needsReview ───────────────────────────────────────────────────────────────

function budget(overrides: Partial<Budget>): Budget {
	return {
		id: 1,
		name: 'Test',
		startDate: '2026-01-01',
		endDate: '2026-12-31',
		status: 'plan',
		notes: null,
		createdAt: '2026-01-01T00:00:00',
		records: [],
		...overrides,
	};
}

describe('needsReview', () => {
	afterEach(() => {
		vi.useRealTimers();
	});

	it('returns false for non-active budgets', () => {
		const statuses = ['plan', 'closed'] as const;
		for (const status of statuses) {
			// end date in the past but status is not active
			expect(needsReview(budget({ status, endDate: '2020-01-01' }))).toBe(false);
		}
	});

	it('returns false when end date is today (not strictly past)', () => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-06-07T12:00:00'));
		expect(needsReview(budget({ status: 'active', endDate: '2026-06-07' }))).toBe(false);
	});

	it('returns false when end date is in the future', () => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-06-07T12:00:00'));
		expect(needsReview(budget({ status: 'active', endDate: '2026-12-31' }))).toBe(false);
	});

	it('returns true when active budget is strictly past end date', () => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-06-07T12:00:00'));
		expect(needsReview(budget({ status: 'active', endDate: '2026-06-06' }))).toBe(true);
		expect(needsReview(budget({ status: 'active', endDate: '2020-01-01' }))).toBe(true);
	});

	it('uses midnight normalisation — same calendar day is not overdue', () => {
		vi.useFakeTimers();
		// 11:59 PM on end date: midnight today == midnight end → not overdue
		vi.setSystemTime(new Date('2026-06-07T23:59:59'));
		expect(needsReview(budget({ status: 'active', endDate: '2026-06-07' }))).toBe(false);
	});
});

// ── shouldAutoActivate ────────────────────────────────────────────────────────

describe('shouldAutoActivate', () => {
	const now = new Date('2026-06-07T12:00:00');

	it('keeps a plan budget before its start date', () => {
		expect(shouldAutoActivate(budget({ status: 'plan', startDate: '2026-06-08' }), now)).toBe(false);
	});

	it('activates a plan budget on its start date', () => {
		expect(shouldAutoActivate(budget({ status: 'plan', startDate: '2026-06-07' }), now)).toBe(true);
	});

	it('activates a plan budget after its start date, even past its end date', () => {
		expect(shouldAutoActivate(budget({ status: 'plan', startDate: '2026-01-01', endDate: '2026-01-31' }), now)).toBe(true);
	});

	it('never changes non-plan budgets', () => {
		for (const status of ['active', 'closed'] as const) {
			expect(shouldAutoActivate(budget({ status, startDate: '2020-01-01' }), now)).toBe(false);
		}
	});
});

// ── daysOverdue ───────────────────────────────────────────────────────────────

describe('daysOverdue', () => {
	afterEach(() => {
		vi.useRealTimers();
	});

	it('returns 0 when end date is today or in the future', () => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-06-07T12:00:00'));
		expect(daysOverdue(budget({ endDate: '2026-06-07' }))).toBe(0);
		expect(daysOverdue(budget({ endDate: '2026-12-31' }))).toBe(0);
	});

	it('returns the number of full days past end date', () => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-06-10T12:00:00'));
		// 3 full days after Jun 7
		expect(daysOverdue(budget({ endDate: '2026-06-07' }))).toBe(3);
	});

	it('floors partial days', () => {
		vi.useFakeTimers();
		// 1.5 days after — should floor to 1
		vi.setSystemTime(new Date('2026-06-08T12:00:00'));
		expect(daysOverdue(budget({ endDate: '2026-06-07' }))).toBe(1);
	});
});

// ── formatDate (per-format) ───────────────────────────────────────────────────

describe('formatDate per-format', () => {
	it("default → 'Jun 1, 2026' (backward-compatible, no-arg call)", () => {
		expect(formatDate('2026-06-01')).toBe('Jun 1, 2026');
		expect(formatDate('2026-06-01', 'default')).toBe('Jun 1, 2026');
	});

	it("iso → '2026-06-01'", () => {
		expect(formatDate('2026-06-01', 'iso')).toBe('2026-06-01');
		expect(formatDate('2026-12-31', 'iso')).toBe('2026-12-31');
	});

	it("long → 'June 1, 2026'", () => {
		expect(formatDate('2026-06-01', 'long')).toBe('June 1, 2026');
		expect(formatDate('2026-01-15', 'long')).toBe('January 15, 2026');
		expect(formatDate('2026-12-31', 'long')).toBe('December 31, 2026');
	});

	it("dayfirst → '1 June 2026'", () => {
		expect(formatDate('2026-06-01', 'dayfirst')).toBe('1 June 2026');
		expect(formatDate('2026-01-15', 'dayfirst')).toBe('15 January 2026');
		expect(formatDate('2026-12-31', 'dayfirst')).toBe('31 December 2026');
	});

	it('returns empty string for missing/malformed input regardless of format', () => {
		expect(formatDate('', 'iso')).toBe('');
		expect(formatDate('not-a-date', 'long')).toBe('');
		expect(formatDate('2026-13-01', 'dayfirst')).toBe(''); // month out of range
	});
});

describe('backupFileName', () => {
	it('puts the local date and time in the name', () => {
		expect(backupFileName(new Date(2026, 2, 5, 9, 7))).toBe('equilibrium-2026-03-05-0907.db');
	});
});
