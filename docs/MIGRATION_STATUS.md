# v0.3.0 migration status

## Implemented in source

- Replaced the prior local Axum/loopback-server window setup with a native Tauri 2 window loading the local frontend directly.
- Consolidated app functionality into Rust Tauri commands.
- Added JSON settings persistence with atomic temp-file replacement.
- Added SQLite storage for revision notes and study-activity timestamps.
- Added secure API-key persistence through the platform credential store.
- Added an asynchronous Rust HTTP client for OpenAI-compatible chat-completions APIs.
- Added a guided-tutor system instruction that explains methods and gives a next step instead of returning ready-to-submit school answers.
- Added local image metadata and resizing commands using the Rust image crate.
- Added validated HTTP/HTTPS browser hand-off using the user's system browser.
- Rebuilt the UI as a lightweight static frontend; no Node runtime is needed by the installed app.
- Added Windows NSIS/MSI packaging through Tauri and a Windows GitHub Actions build workflow.

## Intentionally not included

This project is not a browser automation agent for school platforms. It does not attach through CDP, intercept school-site traffic, parse activity/question payloads, read page contents, autofill school credentials, navigate homework task queues, or enter/check/submit answers. The student supplies the material they want explained.

## Verification status

The project files and Windows CI workflow are prepared. This execution environment does not have `rustc` or `cargo`, so a local Rust compile and Windows installer build could not be run here. The first GitHub Actions run is the compile/package verification step. JavaScript syntax and JSON configuration should be checked before publishing a release.
