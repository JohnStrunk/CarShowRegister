---
name: create-release
description: >-
  Prepare and tag a Car Show Register release, draft user-focused release notes
  from merged pull requests, and update the draft GitHub Release created by CI.
  Use when asked to "make a release", "create a release", "cut a release", or
  "draft release notes".
---

# Creating a Release

Follow these steps in order. Do **not** publish a release (never pass
`--draft=false` or finalize a draft release). The user always publishes the
release manually on GitHub.

## 1. Confirm Versions

1. Fetch the latest branch state and tags:

   ```sh
   git fetch origin main --tags
   ```

2. Find the most recent SemVer release tag:

   ```sh
   git tag -l "v[0-9]*.[0-9]*.[0-9]*" --sort=-v:refname
   ```

   If no matching tag exists, treat this as the initial release.

3. Read `[package] version` in `Cargo.toml` on `origin/main`:

   ```sh
   git show origin/main:Cargo.toml
   ```

4. Ask the user to confirm both:
   - The **previous release** tag (or "none — initial release").
   - The **new release version** in strict SemVer format (`vX.Y.Z` or
     `vX.Y.Z-<prerelease>`, for example `v0.1.0` or `v1.0.0-rc.1`).

Do not continue until the user confirms both values.

## 2. Align `Cargo.toml` via PR -> Merge -> Tag

Compare `[package] version` on `origin/main` to the target version without the
leading `v` (for example, `0.2.0` for tag `v0.2.0`).

- If they **match**, confirm that CI is green on `origin/main` and go to
  Step 3.
- If they **do not match**, do the following:
  1. Create a dedicated git worktree and branch `release/vX.Y.Z` from
     `origin/main`.
  2. Update `[package] version` in `Cargo.toml` to `X.Y.Z`.
  3. Update `Cargo.lock` so `cargo build --locked` passes (for example,
     `cargo check --workspace`).
  4. Commit the change on `release/vX.Y.Z` and include the user's required
     `Co-authored-by` trailer.
  5. Push the branch and open a pull request with `gh pr create`. In the PR
     body, include the required EARS requirements section stating that no EARS
     requirements were added, removed, or changed.
  6. Wait for CI checks and merge (via Mergify or the user) into `main`.
  7. Run `git fetch origin main --tags` and verify that `Cargo.toml` on
     `origin/main` matches `X.Y.Z` and that CI passed on the merge commit.

## 3. Tag `main` to Trigger the Release Workflow

1. Confirm that the target tag does not exist locally or on `origin`:

   ```sh
   git tag -l "vX.Y.Z"
   git ls-remote --tags origin "refs/tags/vX.Y.Z"
   ```

   If the tag already exists, stop and ask the user how to proceed.

2. Create an annotated tag pointing at `origin/main` and push it:

   ```sh
   git tag -a vX.Y.Z origin/main -m "Release vX.Y.Z"
   git push origin vX.Y.Z
   ```

3. Record the GitHub Actions run ID for the `Release` workflow:

   ```sh
   gh run list --workflow=release.yml --branch vX.Y.Z --limit 5
   ```

## 4. Draft Release Title and Changelog (While the Build Runs)

Do not wait idly for the release build to finish before drafting the notes.

1. Gather all merged pull requests between the previous release tag and the
   new tag:
   - If a previous tag exists, use `git log --merges --first-parent <prev>..vX.Y.Z --oneline`
     and match the merge commit PR numbers (or compare merge timestamps via
     `gh pr list --state merged`).
   - If this is the initial release, collect all merged PRs up to `vX.Y.Z`.
2. Inspect each included PR with `gh pr view <number> --json number,title,labels,body`.
3. Write notes that focus strictly on changes to the user experience:
   - **Include** user-visible features, UI changes, behavioral changes, bug
     fixes that users notice, and security items (including security-motivated
     dependency updates).
   - **Omit** routine dependency updates (for example, standard Renovate PRs)
     and internal CI, test, or tooling changes with no user-visible effect.
4. Draft:
   - A concise **release title** (for example, `v0.2.0 — Windshield Card Printing`).
   - A **changelog** organized under these headings (omit any empty section):
     - `## Added`
     - `## Changed`
     - `## Removed`
     - `## Security`
5. Keep every sentence clear, direct, and free of internal implementation
   jargon.
6. Present the drafted title and changelog to the user for review and edits
   before updating the draft release.

## 5. Update the Draft Release (Never Publish)

1. Wait for the `Release` workflow run to finish:

   ```sh
   gh run watch <run-id> --exit-status
   ```

   If the workflow fails, stop and report the failure details to the user.

2. Verify that the release is still a **draft** and has the expected attached
   assets (`car-show-register-<platform>-<arch>-vX.Y.Z[.exe]` for each enabled
   platform, plus `SHA256SUMS.txt`):

   ```sh
   gh release view vX.Y.Z --json isDraft,isPrerelease,url,assets
   ```

   If `isDraft` is `false`, stop immediately and notify the user. Do not
   modify a published release without explicit instructions.

3. Save the approved changelog to a temporary file and update the draft
   release (always keep `--draft`):

   ```sh
   gh release edit vX.Y.Z --draft --title "<approved title>" --notes-file <notes-file>
   ```

4. Delete the temporary notes file after the update succeeds.
5. Report the draft release URL, prerelease flag status, and attached asset
   names to the user. Remind the user to review the draft and publish it
   manually on GitHub when ready.
