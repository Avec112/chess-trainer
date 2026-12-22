# Tauri 2 as the desktop shell

The app must be a small, fast download that runs on Linux, macOS and Windows without hosting. We use Tauri 2 with a Rust core and a Svelte/TypeScript UI, because it reuses the operating system's web view instead of bundling a browser.

## Considered Options

- **Electron**: identical rendering everywhere, but the download is many times larger.
- **Go with Wails**: a similar architecture, with no clear advantage for this project.

## Consequences

The UI runs on a different web engine on each operating system, so it must be tested on all three. On Linux it depends on WebKitGTK, which makes the AppImage noticeably larger than the other packages.
