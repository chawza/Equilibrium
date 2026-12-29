# Equilibrium

A local-first personal budgeting desktop app: Tauri v2 (Rust, SQLite through `rusqlite`) with a Svelte 5 + TypeScript frontend. No backend and no accounts. The user's data is one SQLite file on their machine, so losing or corrupting it is the worst bug this app can have.

## Commands

```bash
npm run tauri dev      # full app with hot reload; also regenerates src/lib/bindings.ts
npm run check          # type check, the only lint there is
npm test               # frontend unit tests
npm run build && cargo test --manifest-path src-tauri/Cargo.toml   # Rust tests embed ../build, so it must exist
```

Use npm only (`package-lock.json`). E2E tests drive a running debug build: see `e2e-v2/CLAUDE.md`, and `TAURI_PILOT.md` for the tool's macOS problems.

## Rules the code doesn't show

- **Bindings:** `src/lib/bindings.ts` is generated. Never edit it by hand. Import `commands` from `$lib/ipc` and unwrap results with `unwrap` from `$lib/utils/ipc`.
- **New IPC command:** put the logic in `src-tauri/src/db/`, a thin wrapper in `commands/`, and register it in `collect_commands!` in `lib.rs`. Then run a debug build to regenerate the bindings.
- **Integer types:** specta rejects `i64`/`u64`, so use `i32`/`u32` for ids and counts. Sums of amounts must stay `i64` with `#[specta(type = specta_typescript::Number)]`, because a total can pass `i32::MAX`.
- **Migrations:** append to `MIGRATIONS` in `db/migrations.rs`, and never renumber or remove an entry. Make each one safe to run twice. Add the same column or table to `db/schema.rs` for fresh installs.
- **Database file:** debug builds use `equilibrium_dev.db`, or the path in `EQUILIBRIUM_DB`. Never point a test at `equilibrium.db`, which is the user's real data.
- **Dates** are stored as `YYYY-MM-DD` text and compared as text. **Amounts** are whole Rupiah, with no decimals.
- **Editing:** in a record, Enter saves and Escape cancels. Never drop typed text silently: register editors with `utils/open-edits.ts`, and route Escape through `utils/dismiss.ts`.
- **Tag changes** (rename, recolor, delete) must show everywhere at once, so refresh the stores after the database update.
- **Names:** no single-character identifiers, in tests too. Exceptions are in `docs/coding-guidelines.md`.
- **Releases:** merging a version bump in `package.json` publishes a release. Keep bumps out of other PRs, and don't push `v*` tags. See `docs/releasing.md`.

## UI work

The [design canvas](https://claude.ai/artifact/CSWZV7db8gdscf19q3kQzZ) is the source of truth for UI. Before changing UI, read its matching page and `docs/design-system.md`.

- Read it with the artifact tools: `project/canvas.json` lists the artboards by page, `project/<Name>.dc.html` is one artboard, and `project/tokens.css` has the same token names as `src/app.css`. Its sample data is made up.
- It is private to its owner. If you can't open it, say so and work from `docs/` and `src/`.
- Design changes are agreed in the canvas first, then implemented here. When the canvas changes, update `docs/` to match.

## Where to look

- `LESSONS_LEARNED.md`: read it before debugging a build or runtime problem, or changing a pinned crate.
- `docs/data-model.md`: schema, IPC commands, budget lifecycle.
- `docs/screens.md`, `docs/components.md`: behavior of each screen and component.
- `docs/emoji.md`: emoji set and suggestions.

If a doc and the code disagree, trust the code and fix the doc.
