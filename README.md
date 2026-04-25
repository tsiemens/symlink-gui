# symlink-gui

A desktop GUI for managing symlinks in a directory. Built with Tauri v2 (Rust + Svelte 5).

## Prerequisites

**Rust toolchain** (stable):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

**Node.js + pnpm:**
```bash
npm install -g pnpm   # or: npm install -g pnpm --prefix ~/.local
```

**Linux system libraries** (Ubuntu/Debian):
```bash
sudo apt install pkg-config libwebkit2gtk-4.1-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev
```

## Setup

```bash
pnpm install
```

## Development

Run the app in dev mode (hot-reload, requires a display server):

```bash
make run-dev
```

## Testing

Run the backend unit tests (no display server required):

```bash
make test
```

## Type-checking

```bash
make typecheck
```

## Formatting

```bash
make fmt
```

## Build

Build a release `.deb` bundle:

```bash
make build
```

Produces a `.deb` in `src-tauri/target/release/bundle/deb/`.

To build a debug binary without bundling (faster, useful for compile verification):

```bash
make build-debug
```

Produces a binary at `src-tauri/target/debug/symlink-gui`.

## Install / Uninstall

```bash
make install    # sudo dpkg -i the .deb produced by `make build`
make uninstall  # sudo dpkg -r symlink-gui
```

Installing registers a desktop entry, so the app will appear in your system application launcher.

## Usage

```
symlink-gui [PATH]
```

Opens the GUI with the given directory pre-loaded. Without a path, restores the last-used directory (or starts blank).
