# Updating from upstream (checklist)

GitHub opens an issue called "Upstream released vX.Y.Z" when there is news.
Current upstream version in this fork: see `UPSTREAM_VERSION`.

## Normal update

1. `git switch main && git pull && git status` (must be clean)
2. `./scripts/sync-upstream.sh vX.Y.Z`
3. `cargo fmt`
4. `env -u DISPLAY -u WAYLAND_DISPLAY cargo test`
5. `cargo build --release` (this also refreshes `Cargo.lock`; commit it)
6. `git push -u origin HEAD`, open the PR, wait for green CI, merge it
7. `git switch main && git pull`
8. `git push origin upstream --tags` (keeps the clean upstream copy on GitHub)
9. `git tag vX.Y.Z-torrent.1 && git push origin vX.Y.Z-torrent.1`

## If there are conflicts

`git status` lists "Unmerged paths". For each file:

- **"deleted by us"**: a file we removed on purpose (Formula/, bucket/, install.ps1 from
  upstream, upstream workflows, translated READMEs). Run `git rm <file>`.
- **Markers `<<<<<<<` / `=======` / `>>>>>>>`**: keep our additions AND their changes
  (usually both), delete the marker lines, then `git add <file>`.
- **Cargo.toml**: keep their new version/dependencies plus our `librqbit` line,
  our `[[bin]]` section and our repository/homepage URLs.
- **Cargo.lock**: take either side, run `cargo build`, commit the regenerated file.
- **README.md / CHANGELOG.md**: upstream's versions belong in UPSTREAM_README.md /
  UPSTREAM_CHANGELOG.md. Keep our README.md, copy their new text over the UPSTREAM_ file.

Then: `cargo build`, `echo vX.Y.Z > UPSTREAM_VERSION`, `git add -A && git commit`, and
continue from step 3 above.

## Undo everything

    git merge --abort
    git switch main
    git branch -D sync-vX.Y.Z
