# MovieBox-Linux

A Linux build of [moviebox-tui](https://github.com/mesamirh/MovieBox-Tui), the terminal movie and series browser written in Rust, with added support for Stremio addon streams, torrents and Nuvio plugins. It installs as `moviebox-tui-torrent`, so it never conflicts with the original app.

## Install / Update

**Linux (x86_64)**

```bash
curl -fsSL https://raw.githubusercontent.com/MrGodFavourite/MovieBox-Linux/main/install.sh | bash
```

**Android (Termux, aarch64)**: same command. It detects Termux automatically. Then run `pkg install termux-tools nodejs` and install VLC or MX Player.

**Windows 10/11 (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/MrGodFavourite/MovieBox-Linux/main/install.ps1 | iex
```

Run the same command again any time to update, then start the app with `moviebox-tui-torrent`.
Linux installs to `~/.local/bin`; use `--uninstall` to remove it.

## Features

- Browse and search movies and series from the terminal
- Stremio addon support: streams that play in Stremio can play here
- Built-in torrent engine: play torrent and magnet streams directly
- Nuvio plugin repositories (needs Node.js 18+)
- Plays through your external player (mpv, VLC)

Details: [docs/addons-mode.md](docs/addons-mode.md).

## Requirements

- Linux x86_64 (Ubuntu 22.04+ / Linux Mint 21+), Windows 10/11 x86_64, or Android aarch64 via Termux
- mpv or VLC (on Android, any video app such as VLC or MX Player)
- A terminal; kitty is recommended

## Build from source

```bash
sudo apt install build-essential pkg-config libssl-dev
git clone https://github.com/MrGodFavourite/MovieBox-Linux
cd MovieBox-Linux
cargo build --release
./target/release/moviebox-tui-torrent
```

## Releasing

Push a tag; GitHub Actions builds the binary and attaches it plus `SHA256SUMS` to a release:

```bash
git tag v0.1.30-torrent.1 && git push --tags
```

## Relationship to upstream

This repo is a fork: the full upstream history point is tagged `upstream-v0.1.30`, and the changes on top are ordinary commits. See `git diff upstream-v0.1.30` for exactly what differs, and `scripts/sync-upstream.sh` to pull in new upstream releases. The upstream README is kept as [UPSTREAM_README.md](UPSTREAM_README.md).

## Credits & license

Based on [mesamirh/MovieBox-Tui](https://github.com/mesamirh/MovieBox-Tui) by mesamirh. Unofficial and modified; built with the help of AI. Bug reports for this version go to this repo's Issues.

MIT licensed, see [LICENSE](LICENSE) (upstream is dual MIT/Apache-2.0; `LICENSE-APACHE` is kept). Original code © mesamirh; modifications © MrGodFavourite.
