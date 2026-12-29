<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { Plus, Check } from '@lucide/svelte';
	import TagBadge from './TagBadge.svelte';
	import { dismissOnEscape } from '$lib/utils/dismiss';
	import { searchTags } from '$lib/utils/tag-search';
	import { tagsStore } from '$lib/stores/tags.svelte';
	import { TAG_COLORS } from '$lib/constants/tag-colors';
	import type { Tag, ColorKey } from '$lib/types';

	interface Props {
		tags: Tag[];
		align?: 'left' | 'right';
		onchange: (tagIds: number[]) => void;
	}

	let { tags, align = 'left', onchange }: Props = $props();

	const ALL_COLORS: ColorKey[] = [
		'red', 'orange', 'amber', 'green', 'teal',
		'blue', 'indigo', 'purple', 'pink', 'gray'
	];

	let open = $state(false);
	let query = $state('');
	let newColor = $state<ColorKey>('blue');
	let containerEl: HTMLDivElement;
	let triggerEl: HTMLButtonElement;
	let searchEl = $state<HTMLInputElement>();
	let creating = $state(false);

	let normalizedQuery = $derived(query.trim().toLowerCase());
	let available = $derived(searchTags(tagsStore.list, tags.map((tag) => tag.id), normalizedQuery));
	// What Enter picks. Without a query nothing is highlighted, so Enter can't add a tag by accident.
	let bestMatch = $derived(normalizedQuery ? available[0] : undefined);
	let exactMatch = $derived(tagsStore.list.some((tag) => tag.name === normalizedQuery));
	let canCreate = $derived(normalizedQuery.length > 0 && !exactMatch && !tags.some((tag) => tag.name === normalizedQuery));

	function handleOutsideClick(e: MouseEvent) {
		if (containerEl && !containerEl.contains(e.target as Node)) {
			open = false;
			query = '';
		}
	}

	onMount(() => {
		document.addEventListener('mousedown', handleOutsideClick);
	});
	onDestroy(() => {
		document.removeEventListener('mousedown', handleOutsideClick);
	});

	$effect(() => {
		if (open) return dismissOnEscape(closeSearch);
	});

	// Not `autofocus`: Svelte skips it while another element, such as the "tag" button, has focus.
	$effect(() => {
		searchEl?.focus();
	});

	function closeSearch() {
		open = false;
		query = '';
		triggerEl.focus();
	}

	/** Enter attaches the highlighted tag, and creates one only when no tag matches. */
	function handleSearchKeydown(e: KeyboardEvent) {
		if (e.key !== 'Enter' || e.isComposing) return;
		// Focus moves to the "tag" button, which must not receive this Enter as a click.
		e.preventDefault();
		if (bestMatch) {
			addTag(bestMatch.id);
			closeSearch();
		} else if (canCreate) {
			handleCreate();
		}
	}

	function addTag(tagId: number) {
		const newIds = [...tags.map((tag) => tag.id), tagId];
		onchange(newIds);
		query = '';
	}

	function removeTag(tagId: number) {
		const newIds = tags.filter((tag) => tag.id !== tagId).map((tag) => tag.id);
		onchange(newIds);
	}

	async function handleCreate() {
		if (!canCreate || creating) return;
		creating = true;
		try {
			const newTag = await tagsStore.create(normalizedQuery, newColor);
			addTag(newTag.id);
			closeSearch();
		} catch {
			// ignore
		} finally {
			creating = false;
		}
	}
</script>

<div
	bind:this={containerEl}
	style="display: flex; align-items: center; gap: 5px; flex-wrap: wrap; flex: 1; min-width: 0;"
>
	{#each tags as tag}
		<TagBadge {tag} removable onremove={() => removeTag(tag.id)} />
	{/each}

	<div style="position: relative;">
		<button
			bind:this={triggerEl}
			type="button"
			onclick={() => { open = !open; }}
			style="
				display: inline-flex; align-items: center; gap: 3px;
				padding: 2px 9px; border-radius: 9999px; font-size: 12px; font-weight: 500;
				border: 1px dashed hsl(var(--border)); background: transparent;
				color: hsl(var(--muted-foreground)); cursor: pointer; line-height: 18px;
				transition: border-color 0.12s, color 0.12s;
			"
			onmouseenter={(e) => {
				const el = e.currentTarget as HTMLElement;
				el.style.borderColor = 'hsl(var(--muted-foreground) / 0.5)';
				el.style.color = 'hsl(var(--foreground))';
			}}
			onmouseleave={(e) => {
				const el = e.currentTarget as HTMLElement;
				el.style.borderColor = 'hsl(var(--border))';
				el.style.color = 'hsl(var(--muted-foreground))';
			}}
		>
			<Plus size={11} />tag
		</button>

		{#if open}
			<div
				style="
					position: absolute; top: 100%; margin-top: 4px; width: 210px;
					{align === 'right' ? 'right: 0;' : 'left: 0;'}
					background: hsl(var(--popover)); border: 1px solid hsl(var(--border));
					border-radius: var(--radius); box-shadow: 0 4px 16px rgba(0,0,0,0.1);
					z-index: 70; padding: 8px;
				"
			>
				<!-- Search input -->
				<input
					bind:this={searchEl}
					type="text"
					bind:value={query}
					placeholder="Search or create…"
					onkeydown={handleSearchKeydown}
					style="
						width: 100%; height: 30px; padding: 0 8px; font-size: 13px;
						border: 1px solid hsl(var(--input)); border-radius: 6px; outline: none;
						margin-bottom: 6px; box-sizing: border-box;
						background: hsl(var(--background)); color: hsl(var(--foreground));
					"
					onfocus={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--ring))'; }}
					onblur={(e) => { (e.currentTarget as HTMLElement).style.borderColor = 'hsl(var(--input))'; }}
				/>

				<!-- Available tags -->
				<div style="max-height: 150px; overflow-y: auto; display: flex; flex-direction: column; gap: 1px;">
					{#each available as availableTag}
						{@const dot = TAG_COLORS[availableTag.color as ColorKey]?.dot ?? '#6B7280'}
						{@const highlighted = availableTag.id === bestMatch?.id}
						<button
							type="button"
							data-highlighted={highlighted}
							onclick={() => { addTag(availableTag.id); open = false; }}
							style="
								display: flex; align-items: center; gap: 7px; padding: 5px 7px;
								border: none; background: {highlighted ? 'hsl(var(--accent))' : 'transparent'}; border-radius: 5px; cursor: pointer;
								font-size: 13px; text-align: left; color: hsl(var(--foreground)); width: 100%;
							"
							onmouseenter={(e) => { (e.currentTarget as HTMLElement).style.background = 'hsl(var(--accent))'; }}
							onmouseleave={(e) => { (e.currentTarget as HTMLElement).style.background = highlighted ? 'hsl(var(--accent))' : 'transparent'; }}
						>
							<span style="width: 8px; height: 8px; border-radius: 50%; background: {dot}; flex-shrink: 0;"></span>
							{availableTag.name}
						</button>
					{/each}
					{#if available.length === 0 && !canCreate}
						<div style="font-size: 12px; color: hsl(var(--muted-foreground)); padding: 6px 7px;">
							No tags found
						</div>
					{/if}
				</div>

				<!-- Create new tag section -->
				{#if canCreate}
					<div style="border-top: 1px solid hsl(var(--border)); margin-top: 6px; padding-top: 8px;">
						<div style="font-size: 11px; color: hsl(var(--muted-foreground)); margin-bottom: 6px;">
							Create "<strong style="color: hsl(var(--foreground));">{normalizedQuery}</strong>" with color
						</div>
						<div style="display: flex; gap: 4px; flex-wrap: wrap; margin-bottom: 8px;">
							{#each ALL_COLORS as c}
								{@const dot = TAG_COLORS[c].dot}
								{@const selected = c === newColor}
								<button
									type="button"
									title={c}
									onclick={() => (newColor = c)}
									style="
										width: 20px; height: 20px; border-radius: 50%; cursor: pointer;
										background: {dot}; padding: 0;
										border: {selected ? '2px solid hsl(var(--foreground))' : '2px solid transparent'};
										box-shadow: {selected ? '0 0 0 1px hsl(var(--background)) inset' : 'none'};
									"
								>
									{#if selected}
										<Check size={10} color="#fff" />
									{/if}
								</button>
							{/each}
						</div>
						<button
							type="button"
							onclick={handleCreate}
							disabled={creating}
							style="
								width: 100%; font-size: 13px; font-weight: 500;
								padding: 5px 10px; border-radius: 6px; border: none;
								background: hsl(var(--primary)); color: hsl(var(--primary-foreground));
								cursor: {creating ? 'not-allowed' : 'pointer'}; opacity: {creating ? 0.6 : 1};
							"
						>
							Create &amp; attach
						</button>
					</div>
				{/if}
			</div>
		{/if}
	</div>
</div>
