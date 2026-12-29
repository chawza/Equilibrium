/**
 * Cursor position closest to `clientX` in a right-aligned text input.
 * Browsers don't expose this for inputs, so the text is measured with a hidden copy.
 */
export function caretAtPoint(input: HTMLInputElement, clientX: number): number {
	const style = getComputedStyle(input);
	const ruler = document.createElement('span');
	ruler.style.cssText = 'position: fixed; visibility: hidden; white-space: pre;';
	ruler.style.fontFamily = style.fontFamily;
	ruler.style.fontSize = style.fontSize;
	ruler.style.fontWeight = style.fontWeight;
	ruler.style.fontVariantNumeric = style.fontVariantNumeric;
	ruler.style.letterSpacing = style.letterSpacing;
	document.body.append(ruler);

	const textRight =
		input.getBoundingClientRect().right -
		parseFloat(style.borderRightWidth) -
		parseFloat(style.paddingRight);
	let closest = input.value.length;
	let closestDistance = Infinity;
	for (let position = 0; position <= input.value.length; position++) {
		ruler.textContent = input.value.slice(position);
		const distance = Math.abs(textRight - ruler.getBoundingClientRect().width - clientX);
		if (distance < closestDistance) {
			closest = position;
			closestDistance = distance;
		}
	}
	ruler.remove();
	return closest;
}
