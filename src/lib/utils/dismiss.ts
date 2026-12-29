/**
 * Popups, menus and dialogs that are open, in the order they were opened.
 *
 * Escape closes only the last one. Page-level Escape handlers (such as "back to the
 * budget list") see the key only when nothing is open.
 */

const openLayers: (() => void)[] = [];

function handleKeydown(event: KeyboardEvent) {
	// Escape that ends an IME composition is not meant for the popup.
	if (event.key !== 'Escape' || event.isComposing) return;
	const closeTopLayer = openLayers.at(-1);
	if (!closeTopLayer) return;
	event.preventDefault();
	event.stopImmediatePropagation();
	closeTopLayer();
}

/**
 * Close this layer on Escape while it is the top one. Call it when the layer opens;
 * returns the function to call when it closes, so it fits `onMount` and `$effect`.
 */
export function dismissOnEscape(close: () => void): () => void {
	// Capture on window: runs before every other key handler in the app.
	if (openLayers.length === 0) window.addEventListener('keydown', handleKeydown, true);
	const layer = () => close();
	openLayers.push(layer);
	return () => {
		const index = openLayers.indexOf(layer);
		if (index === -1) return;
		openLayers.splice(index, 1);
		if (openLayers.length === 0) window.removeEventListener('keydown', handleKeydown, true);
	};
}
