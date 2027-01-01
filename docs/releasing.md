# Releasing

The app version is written in one place: `version` in `package.json`. Tauri reads it from there (`"version": "../package.json"` in `tauri.conf.json`), and so do the sidebar and Settings. The `0.0.0` in `src-tauri/Cargo.toml` is a placeholder that nothing shows.

## Steps

1. On a new branch, run `npm version patch` (or `minor` / `major`). It updates `package.json` and `package-lock.json`, and does not commit or tag.
2. Write what is new in `docs/release-notes/v<version>.md` (see [Release notes](#release-notes)).
3. Optional: run the **Release** workflow by hand on that branch. It builds every installer and publishes nothing. The files are on the run page for 7 days.
4. Open a PR with only the version bump and the notes. Approving it approves the notes too.
5. Merge it after approval. That starts the release.

**Merging a version bump publishes a release.** Keep the bump out of feature and fix PRs.

## Release notes

The release page shows the file `docs/release-notes/v<version>.md`, for example `docs/release-notes/v1.3.1.md`. The name must match `version` in `package.json`, with a `v` in front.

- Write Markdown for people who use the app: what they can do now, what was fixed, and what works differently. Leave out internal changes and PR numbers.
- If the release changes the database, start with a line that says to back up first.
- Group changes under bold labels such as `**New**` and `**Fixed**`, with one bullet per change. Skip labels with nothing under them.
- Don't add a title or a link to the list of changes. The workflow adds both.

See [v1.3.0](release-notes/v1.3.0.md) for an example. CI fails if the file for the current version is missing or empty.

## What the workflow does

`.github/workflows/release.yml` runs when `package.json` changes on `master`:

1. **plan** compares the version with the one before the merge. If it didn't change, the workflow stops. If that version was already released, or its notes are missing or empty, it fails before anything is built. The finished notes are shown on the run page, in test builds too.
2. **build** runs the tests and builds the installers for macOS (Apple Silicon and Intel), Linux and Windows.
3. **publish** checks that all nine files are there with the right version, then creates the tag and the release. The notes are the file from the release PR, followed by a link to all changes since the last release.

## If something goes wrong

- **A build job failed or was cancelled.** Nothing was published. Choose "Re-run failed jobs" on the run. "Cancelled" with no steps run means GitHub had no free macOS machine.
- **The code or the workflow needs a fix.** Merge the fix, then release the next patch version.
- **`.dmg` packaging fails on your own Mac.** Build only the app with `npm run tauri build -- --bundles app`. Releases are packaged on GitHub, so this doesn't affect them.

## Known limits

- The builds are unsigned (see the README).
- Linux builds use `ubuntu-22.04` so they run on older distributions. GitHub is expected to remove it in April 2027; move to `ubuntu-24.04` before then.
