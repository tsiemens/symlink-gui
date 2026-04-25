.PHONY: dev build install uninstall typecheck test fmt clean

# Run the app in dev mode (hot-reload)
run-dev:
	pnpm tauri dev

# Build the executable in src-tauri/target/debug/
build-debug:
	pnpm tauri build --debug --no-bundle

# Build a release .deb bundle
build:
	pnpm tauri build --bundles deb

# Install the .deb produced by `make build`
install:
	sudo dpkg -i src-tauri/target/release/bundle/deb/symlink-gui_*.deb

# Uninstall the .deb package
uninstall:
	sudo dpkg -r symlink-gui

# Type-check Svelte/TS frontend
typecheck:
	pnpm check

# Run Rust unit tests
test:
	cargo test --manifest-path src-tauri/Cargo.toml

# Format Rust source with rustfmt
fmt:
	cargo fmt --manifest-path src-tauri/Cargo.toml

# Remove Rust build artifacts and the Vite output dir
clean:
	cargo clean --manifest-path src-tauri/Cargo.toml
	rm -rf build
