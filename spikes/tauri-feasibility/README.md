# Brahm Tauri feasibility spike

This experimental application shares a React/TypeScript diagnostic UI and a Rust core. SQLite uses an isolated app-data file named `tauri-feasibility.sqlite`. Use synthetic titles. The Swift project in the sibling directory remains macOS research.

## Build and run on a Mac

Use a Mac with macOS 14 or newer, Apple Command Line Tools or Xcode, Node 24 and Rust. Install Apple developer tools with `xcode-select --install` if needed. Verify `xcode-select -p`, `clang --version`, `node --version` and `rustc --version`.

From the repository root:

```sh
cd spikes/tauri-feasibility
rustup toolchain install 1.100.1 --profile minimal --component rustfmt
rustup override set 1.100.1
npm ci
npm run build
cargo test --locked -p brahm-feasibility-core
npm run tauri -- build --debug --no-bundle -- --locked
./target/debug/brahm-tauri-feasibility
```

On Windows use supported MSVC C++ build tools and WebView2. The executable ends in `.exe`. On Debian/Ubuntu install the official Tauri build prerequisites including WebKitGTK 4.1, AppIndicator and xdo development libraries. The [platform matrix](../../docs/18-platform-validation-matrix.md) describes each device check. Build automation is configured for independent OS runners. The build command produces an unbundled binary, so packaging and signing remain separate.

The frontend also builds independently with `npm run build`. A browser outside Tauri displays an explanation and cannot access the local SQLite store. Scope and configuration are described in the [feasibility report](../../docs/17-cross-platform-feasibility.md).
