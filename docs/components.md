# Components

---

## UI Foundation

Components are hand-built — **no shadcn-svelte is installed**. Primitives come directly from `bits-ui` where needed (e.g. popover, dropdown). Icons from `@lucide/svelte`. The `cn()` utility (clsx + tailwind-merge) lives at `src/lib/utils/cn.ts`. The `src/lib/components/ui/` directory is intentionally empty.

---

## Custom Components

All live in `src/lib/components/`.

| Component | What it does |
|---|---|
| `TagBadge.svelte` | Pill badge that resolves fill/text/dot colors from `TAG_COLORS` lookup by color key. Optional dot, optional remove button. |
| `EmojiGrid.svelte` | Emoji picker popover — a "Suggested" single button (auto-suggested from label text) + 6-column grid of all predefined emojis (set defined in `src/lib/constants/emoji.ts`). Selected state: ring + accent bg. |
| `StatusStepper.svelte` | Popover (280px) with visual horizontal stepper — dots connected by lines, clickable stage list, footer note. |
| `RecordRow.svelte` | Two-mode component: view (compact row) and edit (inline expanded). Enter = save, Escape = cancel. An invalid or rejected save keeps the row open with the reason. Saving requires a label and an amount from Rp 1 through Rp 2.147.483.646. If both fields are invalid, the message names both problems. The amount regroups its dots while typing and keeps the cursor beside the same digit. A quick second click after opening the row places the cursor in the amount instead of selecting all of it. Hover shows the done tick (active budgets) and delete buttons. Enter or Space on the label button opens the editor, and focus returns to the button after saving or cancelling. |
| `TagEditor.svelte` | Inline multi-tag attach/detach within record edit mode. Supports creating and attaching a new tag in one step. While searching, the best match is highlighted and Enter attaches it; Enter creates a tag only when nothing matches. |
| `TAccountColumn.svelte` | One side of the budget T-account (inflow or outflow). Renders column header, record rows, dashed add-placeholder, column total, and the done count of an active budget. |
| `DoneFilterBar.svelte` | Line above the T-account of an active budget: "X of Y records done" and the All / Not done control. |
| `BudgetTagFilterBar.svelte` | Line above the T-account while a tag filter is active: "X of Y records", one removable tag per filter, and "Clear filter". |
| `TagDetail.svelte` | Single-tag view inside the tags page: rename, recolor, delete, and a searchable list of the tag's records. |
| `ColorPicker.svelte` | The 10 tag color swatches, used in the tag create form and Tag Detail. |
| `BudgetTagSummary.svelte` | Budget-level "By tag" summary below the T-account. Aggregates each tagged record by inflow/outflow and renders compact dual bars per tag. Untagged records are omitted. |
| `ConfirmPopover.svelte` | Small popover with a message, Cancel and a destructive Delete button, opened from the button it wraps. Used to delete a record, a budget (from its detail page) and a tag. Settings uses its own inline confirmations instead. |
| `ThemeSwitch.svelte` | Toggle switch for dark/light theme — reads/writes `localStorage('eq_theme')` via the theme store. |
| `KeyboardShortcutDialog.svelte` | Modal listing all keyboard shortcuts available in the app. |
| `TagSplitBar.svelte` | Dual-color horizontal bar used in Stats "Breakdown by Tag". Renders an outflow segment + inflow segment proportionally within a single bar track. Total bar width is relative to `max` prop. Hover a segment → tooltip (label + amount). 1.5px inset divider between segments. When only one type is in the filtered set, naturally collapses to a single-color bar. |
| `StatsBudgetPicker.svelte` | Budgets row of the Stats filter: range control, "Include plans", and the searchable Choose… popover. |
| `TagBudgetPanel.svelte` | Stats side panel: one tag's total, average and amount per budget. |
| `CheckMark.svelte` | 16px checkbox box, drawn inside a `role="checkbox"` button. |
| `BudgetNotes.svelte` | Collapsible markdown notes field on the Budget Form. Three idle states: empty (faint "Add a note" button), collapsed (one-line text summary + chevron), expanded (rendered markdown + edit/collapse affordances). Edit mode: left rail border, auto-resizing textarea + Save button; Save and Esc both save; a rejected note stays open with the reason. Supports headings, lists, bold, italic, code, blockquote, links, and `---` dividers. |
| `Pager.svelte` | Range caption ("1–6 of 21 budgets") + previous/next buttons around "Page 1 of 4". Used below the budget list. |
| `DuplicateBudgetModal.svelte` | Centered modal for duplicating a budget — editable name (defaults to "{name} (copy)") and dates that can be edited in either order. On submit, the end date must be on or after the start date. Triggered from the dashboard context menu. |
| `CloseBudgetModal.svelte` | Centered modal shown when an active budget is closed with records that are not done. |
| `DeleteBudgetModal.svelte` | Centered modal for deleting a budget — names the budget and its record count, destructive confirm. Triggered from the dashboard context menu. |
| `BudgetContextMenu.svelte` | Fixed-position right-click context menu anchored at cursor (clamped to viewport). Items: Duplicate and Delete (destructive). Closes on outside click / Escape / scroll. |
| `TourModal.svelte` | 3-slide first-launch tour modal (560px). Slides: Budgets, Inflow & Outflow, Tags. Arrow-key navigation + progress dots. Shown once via `eq_toured` localStorage key. Part of `onboarding/` directory. |
| `BudgetGuideModal.svelte` | First empty-budget guide modal (440px). Mini T-account diagram + 3-step walkthrough. Shown once via `eq_budget_guided` localStorage key. Part of `onboarding/` directory. |
| `TagFilterGuideModal.svelte` | Tag filter guide modal. Shown once via `eq_tag_filter_guided`, when there are enough budgets and tags for filtering to help. Part of `onboarding/` directory. |

---

## Inline / Non-Component Patterns

Some UI patterns are rendered inline in their route rather than as standalone components:

- **Balance summary** — rendered inside `src/routes/budget/[id]/+page.svelte`. Full-width card below the T-account with status headline, signed gap amount, tuner track, and spend/balanced/over zone labels.
- **Status badge pill** — rendered inline wherever needed. Styling resolved via `STATUS_BADGE` lookup in `src/lib/constants/status-badge.ts`.
- **Exclude chip** (Stats) — muted strikethrough pill with a desaturated tag dot and a round × button. Background `hsl(var(--secondary))`, border `1px solid hsl(var(--border))`.
- **Record type control** (Stats) — All / Inflow / Outflow segmented control. The active segment gets a `hsl(var(--background))` background and a subtle shadow; Inflow and Outflow use their own text color when active.
- **CSV import** — rendered inside `src/routes/import/+page.svelte`. See `docs/screens.md`.
- **Tag Detail** — `src/routes/tags/+page.svelte` shows `TagDetail.svelte` when the URL's `tag` query parameter matches a loaded tag.

---

## Key Component Behaviors

**RecordRow (edit mode):**
- Ring border on the edit container: `1px solid hsl(var(--ring))` + `box-shadow: 0 0 0 2px hsl(var(--ring) / 0.08)`
- Row 1: emoji picker trigger (32×32) + label input (flex 1) + amount input (140px, "Rp" prefix, right-aligned, digits only)
- Row 2: notes input (full width)
- Row 3: TagEditor + cancel/save actions. Tag changes are saved with the row; Cancel drops them
- An invalid field gets a destructive border, and the reason shows above row 3 (12px, destructive)
- Escape closes an open icon picker or tag search first, then the row
- Opening another record or leaving the page saves the open row first (`src/lib/utils/open-edits.ts`)
- Label input triggers emoji auto-suggest on keystroke (calls `auto_suggest_emoji` via IPC)
- A new record takes the suggested icon unless one is picked. A saved record keeps its icon, even when renamed, until another is picked

**EmojiGrid:**
- Suggested section: single 34×34 button — the auto-suggested emoji from the current label
- Grid: 6 columns, 32×32 buttons, all predefined emojis (set defined in `src/lib/constants/emoji.ts`)
- Selected emoji: `ring-2 ring-ring` + accent background

**StatusStepper:**
- Dot states: past = tinted blue + check icon, current = solid blue (#2563EB) + white center + outer ring, future = border-only
- Clicking any stage item in the list calls `update_budget` with the new status

**TagBadge (removable):**
- 15×15 circular remove button with × icon — appears when `removable` prop is true
- Used in TagEditor (record), tag selector (stats), and Tag Manager

---

## Icon Mapping (@lucide/svelte)

Import from `@lucide/svelte` (scoped package). Never use the deprecated `lucide-svelte`.

| Usage | Lucide icon |
|---|---|
| Budgets nav | `LayoutGrid` |
| Stats nav | `BarChart3` |
| Tags nav | `Tag` |
| Settings nav | `Settings` |
| Add record | `Plus` |
| Back button | `ChevronLeft` |
| Delete | `Trash2` |
| Edit | `Pencil` |
| Save | `Check` |
| Cancel | `X` |
| Export (CSV) | `Download` |
| Import (CSV) | `Upload` |
| Backup database | `Database` |
| Restore database | `Upload` |
| Needs review | `AlertTriangle` |
| Light theme | `Sun` |
| Dark theme | `Moon` |
| App tour | `BookOpen` |
| Budget guide | `LayoutGrid` |
| Keyboard shortcuts | `Keyboard` |
| Budget notes | `StickyNote` |
| Collapse/expand notes | `ChevronDown` / `ChevronUp` |
| Arrow right / unspent | `ArrowRight` |
| Help/question | `HelpCircle` |
