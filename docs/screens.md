# Screens

6 navigable screens (4 primary sidebar routes + Budget Form detail + Import CSV). All are full-height pages inside the sidebar shell. Content is centered with `max-width` per screen.

See the [design canvas](https://claude.ai/artifact/CSWZV7db8gdscf19q3kQzZ) for how each screen looks, in light and dark.

---

## Layout Shell

```
body (overflow: hidden, height: 100vh)
└── #root (display: flex, height: 100vh)
    ├── <aside> sidebar — 56px fixed, full height, border-right
    │     logo (34px rounded square)
    │     nav icons (38×38 ghost buttons, gap 2px)
    │     spacer (flex: 1)
    │     version label ("v" + app version, 10px, muted, 0.6 opacity)
    └── <main> — flex: 1, overflow: auto, padding: 32px
          page content
```

**Sidebar nav:**
| Route | Icon | Tooltip |
|---|---|---|
| `/` | `LayoutGrid` | Budgets |
| `/stats` | `BarChart3` | Stats |
| `/tags` | `Tag` | Tags |
| `/settings` | `Settings` | Settings |

Active state: `bg-secondary` + `text-foreground` + 3×16px left bar indicator (`border-radius: 2px`, `bg-foreground`, positioned −9px from the button's left edge).

**Debug indicator** (debug builds only): an amber `debug` pill (`NEEDS_REVIEW_BADGE` colours, 10px/600 uppercase) sits above the version label at the bottom of the sidebar; its tooltip shows the database path. The window title becomes `Equilibrium (debug)`. Release builds show neither.

---

## 1. Dashboard (`/`)

**Max-width:** 720px, centered

Header: "Budgets" page title + "New budget" button (sm, default variant, Plus icon) aligned right.

**Date-range filter** (below header, margin-bottom 22px):
- "Dates" caption label + two `<input type="date">` pickers (from → to) + "Clear" text button (shown only when active)
- `max` on the start input = current end value; `min` on the end input = current start value
- When active: keeps only budgets whose date range overlaps the filter window (start..end inclusive)
- Both dates are kept when you leave the list and return during the same app session
- "No budgets overlap this date range." empty state when filter active and nothing matches

**Year headings:** cards are grouped under a year heading (`text-section-heading`, margin-bottom 10px, 24px between years), newest year first. A budget belongs to the year of its start date.

Budget cards in a single column, gap `10px`. Sort order inside a year: `active (needs review) → active → plan → closed`, then by `id DESC`. Closed cards: `opacity: 0.55`.

**Each budget card** (hoverable, padding `14px 18px`):
- Row 1: budget name (15px/600, -0.01em) + right-aligned status badges
- Row 2: date range caption — if overdue: "· ended X day(s) ago" in amber. Active budgets with outflow that is not done show "3 left to send · Rp X" on the right
- Row 3 (margin-top 14px): inflow ↑ amount (green) + outflow ↓ amount (red) + net balance right-aligned

**Pager** (below the list, 16px gap): 6 budgets per page, counted across years, so a year can continue on the next page under its own heading.
- Left: "1–6 of 21 budgets" caption. Right: previous button, "Page 1 of 4", next button (30×30, `opacity: 0.4` when disabled)
- Hidden when everything fits on one page
- Changing page scrolls to the top; changing or clearing the date filter returns to page 1
- Opening a budget from the list and going back returns to the same list page

**"Needs review" badge:** shown before the status badge when `status === 'active'` and past `endDate`. Uses amber tag colors + alert icon.

**Interactions:**
- Click card → `/budget/:id`
- Right-click card → context menu: Duplicate (dialog with name and dates) and Delete (confirm dialog that says how many records go with the budget)
- "New budget" → `create_budget` with current month name + first/last of month → navigate to form

---

## 2. Budget Form (`/budget/:id`)

**Max-width:** 800px, centered

**Header:**
- `ChevronLeft` ghost button (32×32, rounded-8, labeled "Back") returns to the in-app page that opened the budget, including its URL query. A budget opened directly goes back to the budget list. Escape closes the topmost popup, dialog or editor first (`src/lib/utils/dismiss.ts`) and goes back when none is open
- Budget name (`text-page-title`, inline-editable)
- Editing the name or dates: Enter or the check button saves, Escape or the X cancels. Leaving the page saves an open name or dates first. If they can't be saved, the page stays, the editor stays open with what was typed, and the reason shows below it (12px, destructive)
- Status badge (clickable → opens **Status Stepper popover**)
- Date range caption below, `padding-left: 44px` (aligns past the back button)
- Margin below: 6px then date caption then 28px gap before notes

**Budget notes** (`BudgetNotes`):
Three display states controlled by whether content exists and whether the user has expanded it:
- **Empty:** faint "Add a note" inline button (note icon, 13px muted text). Click → enters edit mode.
- **Collapsed:** single-line summary row — note icon + first line of text (truncated, ellipsis) + chevron-down indicator. Click → expands.
- **Expanded:** "Notes" collapse button + Edit button, rendered markdown content (click to edit).
- **Edit mode:** left border rail (`2px solid hsl(var(--border))`, `padding-left: 14px`), auto-resizing textarea, hint text "Markdown · Esc or Save to render", and a Save button (`mousedown` commits to avoid blur race). Esc saves too. A rejected note keeps the editor open with the reason in place of the hint, and leaving the page saves the note first.
- Supports: `#/##/###` headings, `- / * / +` bullet lists, `1. 2.` ordered lists, `>` blockquote, `**bold**`, `*italic*`, `` `code` ``, `[text](url)` links, `---` separator.

**T-Account layout:**
```
[── Inflow ── [+] ──────] | [── Outflow ── [+] ─────]
  record rows               record rows
  ┄┄ + Add inflow ┄┄        ┄┄ + Add outflow ┄┄
  (flex spacer)             (flex spacer)
  ─────────────────         ──────────────────
  TOTAL   Rp X.XXX          TOTAL   Rp X.XXX
```

- `display: flex; align-items: stretch`
- Center divider: `1px solid hsl(var(--border))`
- Each column: `flex: 1; min-width: 0; padding: 0 8px`

**Column header:** 8×8 dot (accent color, 0.7 opacity) + uppercase label (13px/600, 0.06em) + `+` ghost button (icon-sm, accent color)

**Dashed "Add" placeholder:**
- `border: 1.5px dashed hsl(var(--border))`, centered "[Plus] Add inflow/outflow"
- Hover: border → column accent at 0.4 opacity, text → accent, bg → accent at 0.04 opacity

**Column total:** `border-top: 1px solid hsl(var(--border))` + "TOTAL" label (12px/500, uppercase) + amount (15px/600, column accent color). On active budgets a second line (12px) shows "5 of 8 done" and "Rp X left to send" (inflow: "left to receive"), or "All sent" / "All received"

**Done ticks** (active budgets only; a plan or closed budget shows no ticks, fading or counts, but keeps the saved ticks):
- Hovering a record, or focusing one of its action buttons with the keyboard, slides in a check button beside the trash button and moves the amount left. At rest amounts line up with the total.
- A done record is faded to `opacity: 0.55`, without a check mark. Its button becomes an undo arrow.
- Line above the T-account: "6 of 10 records done" + All / Not done control. "Not done" hides done records ("Showing 4 of 10 records"); totals stay whole. A column with nothing left says "Everything is sent." or "Everything is received."
- Closing an active budget with open records asks first: "Close with records not done?", naming how many and how much, with "Keep it active" and "Close budget".
- A duplicated budget starts with no ticks.

**Balance summary** (full-width card, `margin-top: 16px`, `padding: 18px 22px`):
- Headline row: state icon + label + hint, with signed gap amount aligned right.
- States:
  - No records yet: muted plus icon and guidance text.
  - Balanced: inflow-green check icon and `Rp 0` difference.
  - Needs allocating: amber accent and `+ Rp X` unspent amount.
  - Over budget: muted orange accent and `- Rp X` over amount.
- Tuner track: left 44% "Spend more" zone, center 12% balanced target, right 44% "Over budget" zone.
- Needle: centered when balanced, moves left/right by the signed gap relative to inflow or outflow, clamped to the track ends.
- Footer labels: "Spend more", "Balanced", and "Over budget"; active state gets stronger weight and accent color.

**By tag summary** (below the balance summary):
- Section heading "By tag" with inflow/outflow legend.
- One row per tag used in this budget. A multi-tagged record contributes its full amount to each attached tag.
- Untagged records are excluded.
- Empty state: "No tagged records yet." when the budget has records but none carry tags.
- Row layout: TagBadge (96px) beside two stacked lines, inflow above outflow, each with its amount (96px) and a bar.
- Rows sort by combined inflow + outflow total descending.

**Tag filter** (screen-only, not saved):
- Click a tag on a record or in "By tag" to filter. With several tags, a record must carry all of them.
- Filter line above the T-account: "X of Y records" + active tags (click to remove) + "Clear filter".
- Columns show "Filtered total" with "of Rp X" below it, and `No inflow carries "tag"` when nothing matches.
- The balance summary always uses every record. "By tag" keeps its full totals, dims unselected tags and hides tags that would match nothing ("N more tags hidden — no matching records").

**Status Stepper popover** (280px wide):
- Label "BUDGET LIFECYCLE" (11px, semibold, uppercase)
- Horizontal progress: 3 dots (plan, active, closed) connected by lines (past = blue with check, current = solid blue ring, future = border-only)
- Clickable list of stages with name + description
- Footer: "Stages run in order, but you can jump to any stage."

---

## 3. Stats (`/stats`)

**Max-width:** 720px, centered

Header: "Stats" + right caption with the budgets covered, e.g. "Last 6 · 6 budgets" or "Chosen budgets · 3 budgets"

**Filter card** (always visible, above all charts):

Four filter rows inside a card (`padding: 16px 20px`). Header row: "Filter" label (left) + "Clear all" button (right, only when a tag or type filter is active; it keeps the budgets row).

- **Budgets row** (`label: "Budgets"`) — segmented control: All / Last 3 / Last 6 (default) / Last 12 / Choose…, newest by start date. "Include plans" checkbox on the right, off by default, hidden for Choose…
  - Choose… opens a 360px popover: search box (matches name or dates), one checkbox row per budget with dates and status, "N budgets chosen", and Done. It starts from the budgets already on screen; ticks stay while searching.
- **Include row** (`label: "Include"`) — AND-tag filter. Removable `TagBadge` pills + "Add tag" dropdown. Dropdown is guided: only shows tags present on currently-matching records (adding one always keeps at least one match). When ≥2 tags selected, shows caption "records with all N". Empty = no tag filter.
- **Exclude row** (`label: "Exclude"`) — OR-drop filter. `ExcludeChip` pills (strikethrough, muted) + "Hide tag" dropdown. Records carrying ANY excluded tag are removed from the result. Placeholder caption "e.g. hide unconfirmed records" when empty.
- **Type row** (`label: "Type"`) — `RecordTypeToggle` segmented control: All / Inflow / Outflow.

Footer (below a border): live match count — `"X of Y records match · across Z budgets"` when filter is active; `"Y records"` when inactive. Green dot when matches > 0, muted dot when 0.

Filter state persists to `localStorage('eq_statsFilter')` as `{ tagIds: string[], excludeTagIds: string[], recordType: 'all'|'inflow'|'outflow', scope: { range, includePlans, chosenIds } }`. Replaces the old `eq_statsTags` key on first read.

When the stats query fails, an alert shows "Stats couldn't be loaded. Your data is safe." in place of the record count and empty states. A failed budget load with an empty list shows the same alert and hides the header caption. "Try again" reloads budgets and stats. Changing a filter also retries the stats query.

**Empty state** (when matchCount === 0):
- Centered card with chart icon, "No records match this filter" heading, contextual explanation (adapts to which filter axes are active), "Clear filters" outline button.

**No budget in scope:** one card says to choose a budget, or to turn on "Include plans" when there are only plans.

**Summary tiles** (2-column grid, gap 10px; only shown when matchCount > 0):
- Total inflow tile: `+Rp X.XXX.XXX` in inflow color (17px/600). Dims to opacity 0.5 when type = 'outflow'.
- Total outflow tile: `−Rp X.XXX.XXX` in outflow color. Dims to opacity 0.5 when type = 'inflow'.
- Each tile has a caption "Rp X average per budget", over the budgets covered.

**Inflow vs Outflow card** (only shown when matchCount > 0):
- Title: "Inflow vs Outflow" normally; "Inflow by lifecycle" when type = inflow; "Outflow by lifecycle" when type = outflow.
- Two horizontal bars (inflow row, outflow row). When type filter is set to a single type, only that bar is rendered.
- Each bar segmented by budget status, with opacity encoding lifecycle stage:
  - `closed`: 1.0 — `active`: 0.62 — `plan`: 0.34
- Segment dividers: 1.5px inset right shadow
- Hover segment → tooltip: status label + formatted amount
- Legend below: colored squares + status labels + caption

**Breakdown by Tag card** (only shown when matchCount > 0):
- Title: "Breakdown by Tag" when no include tags active; "Co-occurring Tags" when include tags are set (included tags are excluded from this chart — they'd be at 100% and add noise).
- Tag count caption top-right.
- Horizontal bar chart per tag: `[TagBadge 90px] [TagSplitBar] [amount 100px] [chevron]`. Each row is a button that opens the tag panel.
- Bar max is the highest single-tag total in the current filtered set.
- Legend adapts to active type filter (hides the irrelevant color swatch).
- Empty state caption when no tags in filtered set.

**Tag panel** (360px, right side, scrolls on its own):
- Tag badge, close button, total, and "Rp X average over N budgets" (budgets that use the tag).
- One row per budget, newest first: name, amount, dates, thin bar. A row opens that budget. "Not used in N other budgets." closes the list.
- Another tag row switches the panel. The same row, the close button or Escape closes it.
- From 1200px window width it sits beside the page. Below that it slides over it.

---

## 4. Tag Manager (`/tags`)

**Max-width:** 620px, centered

Header: "Tags" + "New tag" button (sm). Subtitle: "N tags · select a tag to view its records and edit it."

**Create form** (collapsible card, ring-tinted border when open):
- Text input (flex 1) + live tag preview pill
- Color picker (10 swatches, 24×24, dot colors)
- Cancel + "Create tag" buttons

**Search and sort:** "Search tags…" input + segmented control (A–Z / Most used / Least used).

**Tag list** (single card, 10 per page):
- Each row: TagBadge (150px column) + usage count + chevron. Click → tag detail
- Row dividers: `1px solid hsl(var(--border))`
- Pagination below when there are more than 10 tags
- Empty states: "No tags yet. Create one to get started." and "No tags match your search."

**Tag detail** (`/tags?tag=<id>`)

- "All tags", the Tags sidebar button, Cmd/Ctrl+3, and deleting the tag all return to `/tags`. An invalid or unknown tag ID shows the tag list
- Edit card: live preview badge + record count + totals, name input, color picker, "Delete" (confirm popover) and "Save changes" (dimmed until something changes)
- Records: "Search records by title…" + All / Inflow / Outflow control, list of 6 per page. Click a record to open its budget with that record ready to edit. Use the budget's Back button to return to the tag's records

**Validation:**
- Empty name → "Tag name cannot be empty."
- Duplicate name → "A tag named 'X' already exists."

Changes must propagate immediately across all budgets and records.

---

## 5. Settings (`/settings`)

**Max-width:** 560px, centered. 5 sections, in this order: Appearance, Help, Data, Danger Zone, About.

**Appearance**
- Dark mode toggle row: icon (Moon/Sun) + label + description + `ThemeSwitch` (iOS-style 44×26 pill button)
- Date format row: Calendar icon + segmented control (Jun 1 / ISO / Long / D M), example on hover

**Data** (one card, rows with dividers)
- Export to CSV (Download icon + outline button) → exports all budgets and records as a spreadsheet, with budget notes and statuses
- Import from CSV (Upload icon + outline button) → navigates to `/import`; a "template" button beside it downloads a starter CSV
- Backup database (Database icon + outline button) → saves a full SQLite snapshot; the suggested name holds the date and time
- Restore database (Upload icon + outline button) → replaces all current data with a backup file; confirmation: inline "Replaces all data and restarts. Sure? [Cancel] [Restore]", then a full-window "Restoring database…" overlay. After the restart a toast names the file that keeps the previous data

**Help** (one card, rows with dividers)
- App Tour (Book icon + "Show again" outline button) → opens `TourModal`
- Budget Guide (Grid icon + "Show again" outline button) → opens `BudgetGuideModal`
- Tag Filter Guide (Filter icon + "Show again" outline button) → opens `TagFilterGuideModal`
- Keyboard Shortcuts (Keyboard icon + "View" outline button) → opens `KeyboardShortcutDialog`

**Danger Zone** (card with `border-color: hsl(var(--destructive) / 0.2)`)
- "Reset all data" + "Permanently deletes all budgets, records and tags. Back up first." + destructive button
- Confirmation: inline replacement — hide the button, show "Are you sure? [Cancel] [Delete everything]" — no AlertDialog

**About**
- Logo (36×36) + "Equilibrium" (15px/600) + version caption
- "A local-first personal budgeting app. Built with Tauri + Svelte. Your data stays on your machine."
- Debug builds only: a divider row with the `debug` pill + `Database: <path>` (mono caption)

---

## 6. Import from CSV (`/import`)

Accessed from Settings → "Import from CSV". Sidebar shows `settings` as active.

**Max-width:** 640px, centered

**Header:**
- Ghost back button (icon-sm) + "Import from CSV" title (18px/700)
- Subtitle: "Upload a CSV of records. Accept or decline each one before adding them to your budgets."

**Browse area** (full-width button; no drag and drop):
- Dashed border (`1.5px dashed hsl(var(--border))`), `padding: 40px 24px`, center-aligned
- Upload icon (44×44 rounded bg) + "Click to browse a CSV file" + caption "Accepts .csv exported from Equilibrium"
- Hover: border → `hsl(var(--ring))`, background → `hsl(var(--accent))`
- Click opens the native file picker

**Template** (the "template" button is in Settings, beside Import):
- Downloads a starter CSV with headers: `budget, budget_start, budget_end, type, emoji, label, amount, tags, notes` (9 cols, fewer than a full export; see `docs/data-model.md` CSV section)

**Preview section** (shown after file is loaded):
- Rows that can't be read or exceed an editor limit are listed with their reasons in a red "N rows skipped" box above the preview
- Heading "Preview" + caption: `{filename} · N records across M budgets · K declined`
- "Clear" ghost button to reset
- Records grouped by budget — one `EqCard` per budget group:
  - **Group header** (`padding: 12px 16px`, bottom border): grid icon + budget name + badge ("New budget" in primary color or "Add to existing" in default) + date range caption (for new budgets) + "N of M kept" caption right-aligned ("No records" for a budget without any)
  - **Each record row** (`padding: 9px 16px`, dividers between rows):
    - Emoji (16px, fades to 0.4 when declined)
    - Label (13px/500, line-through + muted when declined)
    - Tag badges (flex fill, fades when declined)
    - **Type toggle button:** colored arrow icon (↓ inflow / ↑ outflow) + amount — clicking flips inflow↔outflow; disabled-looking when declined
    - **Accept button:** 26×26 icon button, `check` icon — active = green tint bg + green icon
    - **Decline button:** 26×26 icon button, `x` icon — active = destructive tint bg + red icon
    - Declined rows: light destructive background tint (`hsl(var(--destructive) / 0.05)`)

**Footer actions** (right-aligned):
- "Cancel" outline button → back to settings
- "Import N records" primary button — disabled when there is nothing to import. Reads "Import N budgets" when the file only has budgets without records
