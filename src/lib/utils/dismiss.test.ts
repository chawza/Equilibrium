import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { dismissOnEscape } from './dismiss';

// Tests run in node, so a bare EventTarget stands in for the window.
let fakeWindow: EventTarget;

function press(key: string, isComposing = false): Event {
	const event = Object.assign(new Event('keydown', { cancelable: true }), { key, isComposing });
	fakeWindow.dispatchEvent(event);
	return event;
}

beforeEach(() => {
	fakeWindow = new EventTarget();
	vi.stubGlobal('window', fakeWindow);
});
afterEach(() => vi.unstubAllGlobals());

describe('dismissOnEscape', () => {
	it('closes only the layer opened last', () => {
		const closeModal = vi.fn();
		const closePopup = vi.fn();
		const releaseModal = dismissOnEscape(closeModal);
		const releasePopup = dismissOnEscape(closePopup);

		press('Escape');
		expect(closePopup).toHaveBeenCalledTimes(1);
		expect(closeModal).not.toHaveBeenCalled();

		releasePopup();
		press('Escape');
		expect(closeModal).toHaveBeenCalledTimes(1);
		releaseModal();
	});

	it('keeps the key from page handlers only while something is open', () => {
		const release = dismissOnEscape(() => {});
		const pageHandler = vi.fn();
		fakeWindow.addEventListener('keydown', pageHandler);

		expect(press('Escape').defaultPrevented).toBe(true);
		expect(pageHandler).not.toHaveBeenCalled();

		release();
		press('Escape');
		expect(pageHandler).toHaveBeenCalledTimes(1);
	});

	it('ignores other keys and Escape during text composition', () => {
		const close = vi.fn();
		const release = dismissOnEscape(close);
		press('Enter');
		press('Escape', true);
		expect(close).not.toHaveBeenCalled();
		release();
	});
});
