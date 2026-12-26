/** Helpers for the CSV import preview. */

/** Key of one preview row, by its position in the parsed file. */
export function previewRowKey(groupIndex: number, recordIndex: number): string {
	return `${groupIndex}-${recordIndex}`;
}

/**
 * Apply the user's choices to the previewed groups: drop declined records, switch
 * inflow/outflow where asked, and leave out groups with nothing left to import.
 */
export function applyPreviewChoices<
	ImportRecord extends { type: string },
	ImportGroup extends { records: ImportRecord[] },
>(
	groups: ImportGroup[],
	declined: { [rowKey: string]: boolean },
	typeOverride: { [rowKey: string]: string }
): ImportGroup[] {
	return groups
		.map((group, groupIndex) => ({
			...group,
			// One pass, so every row keeps its preview position as the key.
			records: group.records.flatMap((record, recordIndex) => {
				const rowKey = previewRowKey(groupIndex, recordIndex);
				return declined[rowKey] ? [] : [{ ...record, type: typeOverride[rowKey] ?? record.type }];
			}),
		}))
		.filter((group) => group.records.length > 0);
}
