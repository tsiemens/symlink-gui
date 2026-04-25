# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

The `Makefile` is the source of truth for development commands:

- `make run-dev` — run the Tauri app in dev mode (hot-reload). Requires a display server.
- `make build-debug` — build a debug binary at `src-tauri/target/debug/symlink-gui` without bundling. Useful for quickly verifying a release-mode-equivalent compile.
- `make build` — produce a `.deb` bundle at `src-tauri/target/release/bundle/deb/`.
- `make install` / `make uninstall` — install/remove the produced `.deb` via `dpkg`.
- `make typecheck` — runs `pnpm check` (svelte-check) for the frontend.
- `make test` — runs `cargo test --manifest-path src-tauri/Cargo.toml`. Backend tests don't need a display server.
- `make fmt` — `cargo fmt` for Rust.

Run a single Rust test: `cargo test --manifest-path src-tauri/Cargo.toml <test_name>` (e.g. `disable_moves_to_disabled_links`).

The frontend `dev`/`build` scripts in `package.json` are invoked by `tauri` itself — don't run `pnpm dev` directly to test the app; use `make run-dev`.

## Architecture

**Stack:** Tauri v2 (Rust backend) + SvelteKit (Svelte 5) frontend in SPA mode (`adapter-static` with `index.html` fallback — there is no SSR).

**Frontend ↔ backend boundary:** the only IPC mechanism is Tauri commands. Every backend operation is registered in `src-tauri/src/lib.rs` (`invoke_handler!` list) and exposed to the frontend via thin wrappers in `src/lib/api.ts`. To add a new operation: implement it in `fs_ops.rs` (or `config.rs`), register a `#[tauri::command]` wrapper in `commands.rs`, add it to the `invoke_handler!` list in `lib.rs`, then add a typed wrapper in `src/lib/api.ts`. Argument names are auto-converted from snake_case (Rust) to camelCase (JS) by Tauri — see `createSymlink` passing `keepBoth`/`linkName` to a Rust fn taking `keep_both`/`link_name`.

**Domain model:** the app manages symlinks in a single user-chosen directory. "Disabled" symlinks live in a `.disabled-links/` subdirectory of that directory — disable/enable are implemented as `fs::rename` between the active dir and `.disabled-links/`, not as a metadata flag. `list_directory` reads both locations and returns a `DirectoryListing { active, disabled }`. The frontend mirrors this split via `activeEntries`/`disabledEntries` stores.

**Symlink semantics:**
- Targets are always stored as **absolute paths** (`fs::canonicalize` on create). `broken` is computed by checking whether the resolved target exists at list time.
- Name collisions in `create_symlink` raise `AppError::Collision` unless `overwrite=true`; `keep_both=true` instead picks `name-2.ext`, `name-3.ext`, etc.
- `disable_symlink`/`enable_symlink` use a millisecond-timestamp suffix (`unique_dest`) to avoid clobbering on rename collision — different from the `-2`, `-3` scheme used by `create_symlink`'s keep-both path.
- `enable_symlink` enforces that the source path is inside a `.disabled-links` directory.

**Error model:** `AppError` (in `src-tauri/src/error.rs`) has a custom `Serialize` impl that emits `{ kind: "io" | "collision" | "other", message: string }`. The frontend `AppError` type in `src/lib/types.ts` matches this shape — frontend code can branch on `e.kind` (e.g. `'collision'`) to drive UI like the collision dialog.

**State:**
- Backend `AppState` (in `commands.rs`) only holds the CLI-provided `initial_directory`, used to override the saved `last_directory` on the first `load_config` call.
- User config is persisted as TOML at `dirs::config_dir()/symlink-gui/config.toml` (`~/.config/symlink-gui/config.toml` on Linux). Writes are atomic (temp file + rename).
- Frontend state lives in Svelte stores (`src/lib/stores.ts`): `currentDirectory`, `activeEntries`, `disabledEntries`, `selectedPaths`, `theme`, plus a `toasts` store with auto-dismiss.

**CLI:** `src-tauri/src/cli.rs` is a hand-rolled arg parser (no `clap`). It handles `-h/--help` and `-V/--version` before Tauri starts and exits the process. A positional path becomes the initial directory (resolved to absolute against `cwd`).

**Frontend entry point:** `src/routes/+page.svelte` is a single-page app — most of the app logic (keyboard shortcuts, drag/drop, dialogs orchestration, config persistence on theme/directory changes) lives there. Components in `src/lib/components/` are mostly presentational + emit events.
