# Releasing

The app version is written in one place: `version` in `package.json`. Tauri reads it from there (`"version": "../package.json"` in `tauri.conf.json`), and so do the sidebar and Settings. The `0.0.0` in `src-tauri/Cargo.toml` is a placeholder that nothing shows.

## Steps

1. On a new branch, run `npm version patch` (or `minor` / `major`). It updates `package.json` and `package-lock.json`, and does not commit or tag.
2. Optional: run the **Release** workflow by hand on that branch. It builds every installer and publishes nothing. The files are on the run page for 7 days.
3. Open a PR with only the version bump. Its description lists what is new.
4. Merge it after approval. That starts the release.

**Merging a version bump publishes a release.** Keep the bump out of feature and fix PRs.

## What the workflow does

`.github/workflows/release.yml` runs when `package.json` changes on `master`:

1. **plan** compares the version with the one before the merge. If it didn't change, the workflow stops. If that version was already released, it fails.
2. **build** runs the tests and builds the installers for macOS (Apple Silicon and Intel), Linux and Windows.
3. **publish** checks that all nine files are there with the right version, then creates the tag and the release. The notes are GitHub's list of merged PRs since the last release.

## If something goes wrong

- **A build job failed or was cancelled.** Nothing was published. Choose "Re-run failed jobs" on the run. "Cancelled" with no steps run means GitHub had no free macOS machine.
- **The code or the workflow needs a fix.** Merge the fix, then release the next patch version.
- **`.dmg` packaging fails on your own Mac.** Build only the app with `npm run tauri build -- --bundles app`. Releases are packaged on GitHub, so this doesn't affect them.

## Known limits

- The builds are unsigned (see the README).
- Linux builds use `ubuntu-22.04` so they run on older distributions. GitHub is expected to remove it in April 2027; move to `ubuntu-24.04` before then.
