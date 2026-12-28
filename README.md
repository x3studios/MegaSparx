# MegaSparx v0.3.0

MegaSparx is a native Rust + Tauri study workspace for Windows. This release restructures the application around a small Rust core and a static HTML/CSS/JavaScript interface. It is designed for explanations, revision notes and local study utilities rather than background automation of school websites.

## Stack

| Component | Technology |
| --- | --- |
| Main application | Rust |
| Desktop window | Tauri 2 / WebView2 |
| Application commands | Rust |
| Browser hand-off | Rust + system browser |
| Network requests | Rust `reqwest` + rustls |
| Data storage | SQLite (`rusqlite`) |
| Settings | JSON |
| API-key storage | Windows Credential Manager (`keyring`) |
| Image processing | Rust `image` crate |
| UI | HTML / CSS / JavaScript |

## Features in this build

- Native resizable Windows desktop window with normal Windows decorations.
- Local SQLite note library, including create, update, list and delete operations.
- JSON settings for theme and AI endpoint/model configuration.
- API keys stored in Windows Credential Manager; keys are not written to `settings.json`.
- Rust HTTP client for OpenAI-compatible chat-completions endpoints.
- Guided tutoring prompt: explains concepts, outlines reasoning and offers a next step instead of producing ready-to-submit schoolwork.
- Rust image inspection and resizing for local study images.
- Safe browser hand-off: opens a user-entered HTTP/HTTPS URL in the system browser.
- Low-overhead UI with no background animation loop or local HTTP server.

## Browser and school-site boundary

The browser helper only opens a URL in the user's normal browser. This build does not attach to a school website or instrument its pages. It contains no Chrome DevTools Protocol session control, school-site network interception, question/activity extraction, saved school-login autofill, automatic task navigation, answer entry or submission. Study material is entered by the student in the Study Coach screen.

## Local data

On Windows, application data is stored under the Tauri application data directory for `com.x3studios.megasparx`. The folder contains:

- `settings.json` — display and AI endpoint/model preferences (never the API key).
- `study.sqlite3` — saved notes and lightweight study activity history.

The AI API key is saved using the Windows Credential Manager through the OS credential provider. AI requests are sent only after the student presses **Explain the method**. The endpoint and model are configurable in Settings.

## Build on Windows 10/11 x64

Requirements: Rust stable (MSVC target), Visual Studio C++ Build Tools with the Windows SDK, and network access for Cargo dependencies.

From the repository root, run:

```powershell
cargo install tauri-cli --version "^2" --locked
Set-Location src-tauri
cargo tauri build
```

Tauri produces an NSIS installer and an MSI in `src-tauri/target/release/bundle/`. WebView2 is required; the Tauri Windows installer handles the WebView2 bootstrapper flow. This repository contains source code and a build workflow, not a precompiled executable.

## CI build

`.github/workflows/build-windows.yml` builds both Windows installer formats on GitHub Actions and uploads them as a workflow artifact. Run it manually from the Actions tab or push a tag beginning with `v`.

## Project layout

```text
MegaSparx/
├── .github/workflows/build-windows.yml
├── docs/MIGRATION_STATUS.md
├── frontend/
│   ├── index.html
│   ├── styles.css
│   ├── app.js
│   └── icons/bolt.svg
└── src-tauri/
    ├── Cargo.toml
    ├── build.rs
    ├── tauri.conf.json
    ├── icons/
    └── src/
        ├── main.rs
        ├── lib.rs
        ├── commands.rs
        ├── database.rs
        └── settings.rs
```
