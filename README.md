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

## Development

```bash
pnpm install
# Run app in development mode
pnpm tauri dev
```

## Testing

Run the backend unit tests (no display server required):

```bash
cd src-tauri && cargo test
```

## Formatting

```bash
cd src-tauri && cargo fmt
```

## Build

```bash
pnpm tauri build
```

Produces `.deb` and `.AppImage` in `src-tauri/target/release/bundle/`.

## Usage

```bash
symlink-gui [PATH]
```

Opens the GUI with the given directory pre-loaded. Without a path, restores the last-used directory (or starts blank).
