# Releasing

The app version is written in one place: `version` in `package.json`. Tauri reads it from there (`"version": "../package.json"` in `tauri.conf.json`), and so do the sidebar and Settings. The `0.0.0` in `src-tauri/Cargo.toml` is a placeholder that nothing shows.

## Steps

1. On a new branch, run `npm version patch` (or `minor` / `major`). It updates `package.json` and `package-lock.json`, and does not commit or tag.
2. Optional: run the **Release** workflow by hand on that branch. It builds every installer and publishes nothing. The files are on the run page for 7 days.
3. Open a PR with only the version bump. Write what is new in its description, under `## Release notes` (see [Release notes](#release-notes)).
4. Merge it after approval. That starts the release.

**Merging a version bump publishes a release.** Keep the bump out of feature and fix PRs.

## Release notes

The workflow copies the text under `## Release notes` in the release PR's description to the GitHub release. It stops at the next `## ` heading or `---` line. Nothing is stored in the repo. See [PR 69](https://github.com/chawza/equilibrium/pull/69) for an example.

- Write for people who use the app: what they can do now, what was fixed, and what works differently. Leave out internal changes and PR numbers.
- If the release changes the database, start with a line that says to back up first.
- Group changes under bold labels such as `**New**` and `**Fixed**`, with one bullet per change.
- Don't add a title or a link to the list of changes. The workflow adds both.

## What the workflow does

`.github/workflows/release.yml` runs when `package.json` changes on `master`:

1. **plan** compares the version with the one before the merge. If it didn't change, the workflow stops. If that version was already released, or the PR has no release notes, it fails before anything is built. The run page shows the notes, in test builds too.
2. **build** runs the tests and builds the installers for macOS (Apple Silicon and Intel), Linux and Windows.
3. **publish** checks that all nine files are there with the right version, then creates the tag and the release. The notes come from the release PR's description, followed by a link to all changes since the last release.

## If something goes wrong

- **The release notes are missing.** Nothing was built. Add them to the merged PR's description, then choose "Re-run failed jobs" on the run.
- **A build job failed or was cancelled.** Nothing was published. Choose "Re-run failed jobs" on the run. "Cancelled" with no steps run means GitHub had no free macOS machine.
- **The code or the workflow needs a fix.** Merge the fix, then release the next patch version.
- **`.dmg` packaging fails on your own Mac.** Build only the app with `npm run tauri build -- --bundles app`. Releases are packaged on GitHub, so this doesn't affect them.

## Known limits

- The builds are unsigned (see the README).
- Linux builds use `ubuntu-22.04` so they run on older distributions. GitHub is expected to remove it in April 2027; move to `ubuntu-24.04` before then.
