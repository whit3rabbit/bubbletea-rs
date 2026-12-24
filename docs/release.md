# Releasing

Covers three repositories. Commands assume they are checked out side by side.

| Repository | Publishes |
|---|---|
| [lipgloss-rs](https://github.com/whit3rabbit/lipgloss-rs) | `lipgloss`, `lipgloss-tree`, `lipgloss-table`, `lipgloss-list`, `lipgloss-extras` |
| `bubbletea-rs` (this one) | `bubbletea-rs` |
| [bubbles-rs](https://github.com/whit3rabbit/bubbles-rs) | `bubbletea-widgets` |

## Why the order matters

`lipgloss-rs` depends on neither of the others. The other two depend on each
other:

- `bubbletea-widgets` depends on `bubbletea-rs` and `lipgloss-extras` from
  crates.io.
- The examples in this workspace depend on `bubbletea-widgets` and
  `lipgloss-extras` from crates.io.

`cargo publish` resolves the whole workspace, examples included. If the examples
ask for a `bubbletea-widgets` version that is not on crates.io yet, publishing
`bubbletea-rs` fails with `failed to select a version for the requirement`.

So release in this order, and never start a step before the previous one is live:

0. `lipgloss-rs`, if it has changes. See its
   [procedure](https://github.com/whit3rabbit/lipgloss-rs/blob/main/docs/release.md)
1. `bubbletea-rs`, with the examples' manifests still on the old widgets version
2. `bubbletea-widgets`, on the new `bubbletea-rs`
3. The examples' manifests here, on the new widgets version. Nothing to publish

Between steps 1 and 3 the examples that use widgets do not compile, because two
versions of `bubbletea-rs` are in the tree ("multiple different versions of
crate `bubbletea_rs`"). That is expected. CI only builds the library.

## Choosing versions

All of them are 0.x, so Cargo treats a minor bump (0.1 to 0.2) as breaking and a
patch bump (0.1.0 to 0.1.1) as compatible.

- `bubbletea-rs` **patch**: release it alone. Existing `bubbletea-widgets`
  versions pick it up, and the race above does not apply.
- `bubbletea-rs` **minor**: `bubbletea-widgets` needs a minor release too, since
  its public API uses `bubbletea-rs` types.
- `bubbletea-widgets` only: do steps 2 and 3.
- `lipgloss-rs` **patch**: release it alone. A **minor** needs a minor release of
  `bubbletea-widgets`, whose API uses `lipgloss` types, and new requirements in
  the examples here.

## Before publishing

Merge or close the open Dependabot pull requests in all three repositories first:

```bash
for r in lipgloss-rs bubbletea-rs bubbles-rs; do gh pr list -R whit3rabbit/$r --author app/dependabot; done
```

A published version can be yanked but never replaced, so test the new pair
together first. `--config` points Cargo at the local checkouts without editing a
manifest.

1. Bump `bubbletea-rs` in `Cargo.toml` here. Bump `bubbletea-widgets` and its
   `bubbletea-rs` requirement in `../bubbles-rs/Cargo.toml`.
2. Test the widgets against the local core, from `bubbles-rs`:

   ```bash
   cargo test --config 'patch.crates-io.bubbletea-rs.path="../bubbletea-rs"'
   ```

3. Build every example against both, from here. Set the examples to the new
   widgets version, build, then **put them back** before committing:

   ```bash
   perl -pi -e 's/^bubbletea-widgets = "[^"]*"/bubbletea-widgets = "NEW"/' examples/*/Cargo.toml
   cargo build --workspace --config 'patch.crates-io.bubbletea-widgets.path="../bubbles-rs"'
   git restore examples/*/Cargo.toml
   ```

4. Run what CI runs, plus the integration tests:

   ```bash
   cargo fmt --all -- --check
   cargo clippy --lib --all-features -- -D warnings
   cargo test --lib --tests --all-features
   cargo test --doc --all-features
   RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
   ```

## Step 1: bubbletea-rs

1. In `CHANGELOG.md`, move the `[Unreleased]` entries under the new version and
   date.
2. Update the versions in `README.md` (install block and status table) and in
   `examples/*/README.md`. Use the new widgets version there, but leave
   `examples/*/Cargo.toml` alone. To find them:

   ```bash
   git grep -nE '(bubbletea-(rs|widgets)|lipgloss-extras).*[0-9]+\.[0-9]+\.[0-9]+' -- '*.md'
   ```

3. Commit, then push `main` and the tag. The tag starts
   `.github/workflows/release.yml`, which publishes the crate and then creates
   the GitHub release:

   ```bash
   git tag vX.Y.Z
   git push origin main
   git push origin vX.Y.Z
   ```

4. Wait until the new version is on the crates.io index:

   ```bash
   curl -s https://index.crates.io/bu/bb/bubbletea-rs | tail -1 | grep -o '"vers":"[^"]*"'
   ```

## Step 2: bubbletea-widgets

In `bubbles-rs`, once step 1 is live:

1. Update `CHANGELOG.md`, `Cargo.toml`, `README.md`, `docs/API.md`, the quick
   start in `src/lib.rs`, and `examples/*/Cargo.toml`.
2. Run `cargo update` and then the tests, this time without `--config`, so they
   use the published `bubbletea-rs`.
3. Commit, tag and push as in step 1. CI there only runs when started by hand:
   `gh workflow run CI`.
4. Wait for the index:

   ```bash
   curl -s https://index.crates.io/bu/bb/bubbletea-widgets | tail -1 | grep -o '"vers":"[^"]*"'
   ```

## Step 3: examples

Back here, once step 2 is live:

```bash
perl -pi -e 's/^bubbletea-widgets = "[^"]*"/bubbletea-widgets = "NEW"/' examples/*/Cargo.toml
cargo update
cargo build --workspace
```

Commit and push. No tag.

Finally, check that the install block from the README builds in a new, empty
project outside these repositories.

## When a release fails

- **`403 Forbidden: authentication failed`**: the `CARGO_REGISTRY_TOKEN` secret
  has expired or been revoked. Each repository has its own copy. Create a token
  on [crates.io](https://crates.io/settings/tokens) with the `publish-update`
  scope for all the crates above, then set it in all three. The command asks for the value, so
  it stays out of the shell history:

  ```bash
  gh secret set CARGO_REGISTRY_TOKEN -R whit3rabbit/lipgloss-rs
  gh secret set CARGO_REGISTRY_TOKEN -R whit3rabbit/bubbletea-rs
  gh secret set CARGO_REGISTRY_TOKEN -R whit3rabbit/bubbles-rs
  ```

- **Nothing was published**: fix the cause and rerun the same run with
  `gh run rerun RUN_ID`. If the fix needs a commit, the tag has to move to it,
  which is only safe while the version is not on crates.io.
- **Published, but no GitHub release**: a rerun fails because the version
  already exists. Use `gh release create vX.Y.Z --generate-notes`.
- **Published, but broken**: `cargo yank --version X.Y.Z CRATE`, then release a
  new patch version.

Publish through the workflow, not from a working copy. A local
`cargo publish --allow-dirty` also uploads untracked files, such as editor and
search indexes.
