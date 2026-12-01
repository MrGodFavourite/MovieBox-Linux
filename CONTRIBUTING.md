# Contributing

This is a fork of [mesamirh/MovieBox-Tui](https://github.com/mesamirh/MovieBox-Tui)
with Stremio torrent streams, a built-in torrent engine and Nuvio plugins.

```bash
cargo fmt
cargo check --all-targets
cargo test
cargo run
```

Keep fork changes small and focused so upstream merges stay easy.
Bugs in features that exist upstream belong in the upstream project; bugs in
torrent/Nuvio/addon changes belong here.

## Syncing with upstream

```bash
./scripts/sync-upstream.sh        # merges upstream/main into a new branch
```
