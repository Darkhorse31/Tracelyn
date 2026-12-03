# Contributing to Tracelyn

## Set up on Windows

Use Windows x64 with Node.js `24.15.0`, Rust `1.100.0`, the MSVC C++ build tools, and Microsoft Edge WebView2. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)

From the repository root, run these commands in PowerShell.

```powershell
rustup toolchain install 1.100.0 --profile minimal --component rustfmt --component clippy --no-self-update
npm.cmd ci
npm.cmd run lint
npm.cmd test
npm.cmd run build
cargo +1.100.0 check --locked --manifest-path src-tauri/Cargo.toml
cargo +1.100.0 test --locked --manifest-path src-tauri/Cargo.toml
cargo +1.100.0 clippy --all-targets --locked --manifest-path src-tauri/Cargo.toml
```

To start the desktop app locally, run `npm.cmd run tauri -- dev`. Use a disposable Windows profile when exercising changes to saved server settings, host trust, or credentials. [Windows CI workflow](.github/workflows/windows-ci.yml) · [Windows WebView verification](docs/audit/build-baseline.md#tr-0104-windows-webview-verification)

## Report bugs and submit changes

Use GitHub issues for ordinary bugs and feature requests. For a bug, include your Windows version, the Tracelyn release tag and asset name or source commit, the steps to reproduce it, and what you observed. Use the private reporting process for suspected vulnerabilities. [Supported Windows release](README.md#supported-windows-release) · [GitHub issues](https://github.com/Darkhorse31/Tracelyn/issues) · [Security policy](SECURITY.md)

In a pull request, describe the affected workflow, the changes, and the checks you ran. List any installer or live checks still pending. Use synthetic or local test data and redact credentials, hostnames, identifiable logs, and personal file paths from reports and attachments.
