# Phase 00 Windows build baseline

TR-0002 · Source commit `e2dff10` · 25 November 2026

## Environment

Windows x64 build 26300, Windows PowerShell 5.1.26100.9818, Node 24.15.0, npm 11.12.1, TypeScript 6.0.3, Vite 8.3.5, Tauri CLI 2.12.4, Visual Studio Build Tools 2022 and WebView2 158.0.4370.33. The alternate Rust installation uses the Windows MSVC target with rustc 1.100.0 and Cargo 1.100.0. [npm manifest](../../package.json) · [Cargo manifest](../../src-tauri/Cargo.toml) · [Tauri config](../../src-tauri/tauri.conf.json)

| Command | Exit | Observed result |
| --- | --- | --- |
| `npm.cmd ci` | 0 | Installed 368 packages. npm printed zero vulnerabilities during install. |
| `npm.cmd run build` | 1 in sandbox, 0 outside sandbox | The first run hit Vite `spawn EPERM` and a native dependency load error. The same command outside the sandbox generated `dist`. Vite warned about `__dirname` support in its future config loader and the 1,264.77 kB JS chunk (373.39 kB gzip). |
| `.\node_modules\.bin\tsc.cmd --noEmit` | 0 | TypeScript passed. |
| `npm.cmd run lint`, `npm.cmd run typecheck`, `npm.cmd test` | 1 each | The scripts are missing. |
| `npm.cmd run tauri -- info` | 0 | Reported WebView2, MSVC, Tauri and the unset CSP. Rust version fields were unavailable with the original environment. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml`, `cargo test --locked --manifest-path src-tauri/Cargo.toml` | 1 each with original defaults | rustup had no default toolchain. Explicit `cargo +stable` attempts exited 101 because the installed toolchain lacked a rustc manifest. |
| `rustup toolchain install stable --profile minimal --no-self-update` | 1 in sandbox, 0 outside sandbox | Installed Rust using temporary `RUSTUP_HOME` and `CARGO_HOME`. The first attempt hit a blocked network route. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` using isolated Rust | 101 in sandbox | No cached `async-trait` package in the fresh offline cache. See follow-up below. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml` using isolated Rust and populated cache | 0 | Windows Rust build check passed. Five warnings remain in Redis collector code. |
| `cargo test --locked --manifest-path src-tauri/Cargo.toml` using isolated Rust and populated cache | 101 before fixture recovery, 0 after | The original checkout failed test compilation at `src-tauri/src/infra/tests.rs:91` and `:191`. The root `*.log` rule excludes the missing `nginx.log` and `auth.log` paths. Restored synthetic data under `nginx-log.txt` and `auth-log.txt` and updated the test-only includes. All 157 tests passed, including the Windows keyring test with a disposable credential entry. |
| `npm.cmd install --prefix node_modules/.tracelyn-audit --no-package-lock --no-audit --no-fund --offline=false playwright axe-core` | 0 outside sandbox | Playwright 1.65.1 and axe-core 4.14.1 were installed in an ignored folder. The first attempt using the default offline policy exited 1 for an uncached dependency. |
| `node node_modules/vite/bin/vite.js preview --host 127.0.0.1 --port 1435 --strictPort` | Started | Served the production frontend on loopback for the mock tests. |
| `node docs/infra-ui-check.mjs node_modules/.tracelyn-audit/node_modules http://127.0.0.1:1435` | 1 before test correction, 0 after | The original script timed out on the missing-integration badge. With assertions for the summary and the explicit Show anyway/Hide controls, 32 mocked screens passed with zero reported accessibility violations, overflow cases, or errors. See AUD-10. |
| `node docs/intel-ui-check.mjs node_modules/.tracelyn-audit/node_modules http://127.0.0.1:1435` | 0 | 56 mocked screens, zero reported accessibility violations, overflow cases, or errors. |
| `npm.cmd run tauri -- build --debug --ci --no-sign` using isolated Rust | 0 outside sandbox | Linked the Windows debug binary and built unsigned x64 MSI and NSIS packages. Warning for the `.app` bundle identifier and the Redis compiler warnings. No installer validation or installation was performed. |
| `npm.cmd run tauri -- dev --no-watch` | Not run | The Windows account has an existing Tracelyn profile and startup uses the OS-level Local AppData known folder. Launch is open pending an isolated Windows profile. `npm.cmd run tauri -- dev --help` completed successfully. |
| `wsl.exe --list --verbose` | 1 outside sandbox | No Linux distribution installed. The sandboxed attempt hit `E_ACCESSDENIED`. See [TR-0005](runtime-baseline.md). |
| `wsl.exe --status` | 0 outside sandbox | WSL 1's optional component is absent, and WSL 2 reports that it cannot start because virtualization is unavailable on this host. |

## Isolated Rust setup

The successful toolchain setup used these paths for both installation and verification. Set `CARGO_NET_OFFLINE=false` on the first online Cargo run if the cache is empty.

```powershell
$env:RUSTUP_HOME = Join-Path ([System.IO.Path]::GetTempPath()) 'tracelyn-phase00-rustup'
$env:CARGO_HOME = Join-Path ([System.IO.Path]::GetTempPath()) 'tracelyn-phase00-cargo'
rustup toolchain install stable --profile minimal --no-self-update
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml
```

## Artifacts and remaining verification

- Debug packages in `src-tauri/target/debug/bundle/`: `msi/Tracelyn_0.1.0_x64_en-US.msi` (11,497,472 bytes) and `nsis/Tracelyn_0.1.0_x64-setup.exe` (7,265,216 bytes).
- Intel and Infrastructure screenshots are under `node_modules/.tracelyn-audit/`. The test dependencies and screenshots are local ignored artifacts.
- PR-01 should make the passing checks repeatable in CI. Record live desktop startup and Linux SSH measurements under [TR-0005](runtime-baseline.md).

## PR-01 Windows CI baseline (2026-11-30)

The Windows workflow pins Node 24.15.0, Rust 1.100.0 and both GitHub Actions dependencies. It runs `npm ci`, the frontend build with TypeScript checking, then locked Cargo check and tests. A separate `npm run typecheck` command supports faster local validation. [Workflow](../../.github/workflows/windows-ci.yml) · [Package scripts](../../package.json)

| Local check | Result |
| --- | --- |
| Clean-copy `npm ci`, `npm run typecheck` and `npm run build` | Passed. Vite retained its existing chunk-size warning. |
| `cargo +1.100.0 check --locked` and `cargo +1.100.0 test --locked` | Passed on Windows. 157 Rust tests passed and five existing Redis warnings remain. |
| `actionlint` 1.7.12 | Zero workflow errors. The first GitHub-hosted run remains pending. |
| `npm audit --json` on the locked clean install | Reported six moderate findings on 2026-11-30, with zero high or critical findings. The report includes direct `shadcn` and transitive `@hono/node-server`, `@ts-morph/common`, `hono`, `minimatch` and `ts-morph` entries. Review compatible dependency updates while preserving the current Tailwind CSS import. |

TR-0105 adds the remaining local and CI checks recorded below. Packaging and native acceptance evidence stays in the earlier baseline and the runtime checklist. [Runtime baseline](runtime-baseline.md)

## TR-0104 Windows WebView verification

The Windows WebView2 smoke builds the real desktop window, policy and IPC handlers with a temporary profile and in-memory SQLite. It checks page startup, fonts, application IPC, native theme, event subscriptions and delivery, file picker opening and cancellation, a download, and denied plugin access, external connections, navigation and pop-ups. The 174 regular Rust tests and the bundled Windows debug build also passed. [Smoke driver](../webview-smoke.cjs) · [Native fixture](../../src-tauri/src/webview/smoke.rs)

Run `npm run build` and `cargo +1.100.0 test --locked --manifest-path src-tauri/Cargo.toml --lib --no-run --features tauri/custom-protocol`. Pass the verification `node_modules` containing Playwright and the test executable printed by Cargo to `node docs/webview-smoke.cjs`. For development, start `npm run dev`, build the test executable without `--features tauri/custom-protocol`, and append `--dev` to the smoke command. The installed MSI and NSIS walkthrough stays in the release checks. [Delivery checkpoint](pr-plan.md#current-implementation-checkpoint)

## TR-0105 project hygiene and dependency audit (2026-12-01)

The Windows CI workflow runs the locked frontend install, Oxlint, Node tests, the production build with TypeScript checking, locked Rust check, Clippy, Rust tests, and both lockfile audits. It reports Rust formatting differences without failing the job. Before TR-0105, rustfmt reported 426 differences across 88 files. Cargo, npm, and Tauri still declare version 0.1.0. A frontend test checks that the manifests and lockfiles agree. [Windows workflow](../../.github/workflows/windows-ci.yml) · [Frontend tests](../../tests/frontend.test.mjs)

| Local check | Result |
| --- | --- |
| Clean-copy `npm ci`, `npm run lint`, `npm test`, and `npm run build` | Passed. Four tests cover SSH trust errors in the frontend bridge, time-range calculation, development and production CSP, and version agreement. The production build still resolves the shadcn stylesheet and reports the existing Vite chunk-size warning. |
| `npm audit --package-lock-only` | Nine findings before the lockfile update and zero after. The update retained the shadcn CSS import and updated React Router. |
| `./scripts/audit-rust.ps1` | 12 vulnerability findings before the update and zero after. The Windows x64 script checks the pinned upstream cargo-audit 0.23.0 release archive against its SHA-256 digest. The resolved fixes include russh 0.65.4, bundled SQLite through libsqlite3-sys 0.39.1, cookie 0.18.3, and url 2.5.9. |
| Locked Rust tests with and without `tauri/custom-protocol` | 174 passed in both build modes. The loopback SSH fixture verified trust approval and rotation, password authentication, encrypted Ed25519 and RSA keys, and command output. The SQLite suite verified metric rollups and retention. Rusqlite's `fallible_uint` feature retains checked conversion for rollup intervals. |
| `cargo check --locked` and `cargo clippy --all-targets --locked` | Both passed. Clippy reported the existing 49 library warnings and 52 test-build warnings, including 44 duplicates. |
| Bundled Windows WebView2 smoke | Passed with the updated frontend and Rust dependencies. The native fixture validated CSP, IPC, theme, events, the file picker, exports, and navigation with disposable state. |
| `actionlint` 1.7.12 | No local workflow errors. The workflow is present locally. GitHub returned 404 when queried for workflow runs, so hosted verification is open. |

RustSec still reports maintenance warnings for `chrono`, `chrono-tz`, `proc-macro-error`, `zbus_names`, `zvariant`, and `zvariant_derive`, and an unsoundness warning for `glib` 0.18.5. Only `chrono` and `chrono-tz` appear in the locked Windows x64 dependency tree. Track their replacement and review the other platform dependency chains before expanding platform support. [RustSec tool release](https://github.com/rustsec/rustsec/releases/tag/cargo-audit%2Fv0.23.0) · [glib advisory](https://rustsec.org/advisories/RUSTSEC-2024-0429)

## TR-0106 dependency-license review (2026-12-01)

At the start of the review, the source had no project license file or license fields in the project manifests. GitHub confirmed that the repository was public, had no detected project license, and had private vulnerability reporting disabled. The owner approved MIT locally on 2026-12-02. [Recorded license decision](pr-plan.md#current-implementation-checkpoint) · [GitHub licensing guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository) · [Private vulnerability reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository)

| Evidence | Finding |
| --- | --- |
| [npm lockfile](../../package-lock.json) | All 372 dependency entries declare a license. This includes build-tool and optional platform entries. A production Vite build with local source maps identified 23 JavaScript dependency names with MIT, Apache-2.0, ISC or a choice of MIT and Apache-2.0. Lightning CSS (MPL-2.0) and caniuse-lite (CC BY 4.0) are build-tool dependencies. |
| [Cargo lockfile](../../src-tauri/Cargo.lock) | Compared locked Cargo metadata against all 612 dependency records. All declare a license. Cargo metadata selected 391 dependencies for Windows x64 and the release-feature tree showed 351 entries through normal edges. Two packages outside the Windows graph, `r-efi` 5.3.0 and 6.0.0, offer MIT or Apache-2.0 as alternatives to LGPL-2.1-or-later. |
| Windows native dependency tree | The selected Rust graph includes `cssparser` 0.37.0, `cssparser-macros` 0.7.1, `dtoa-short` 0.3.5, `option-ext` 0.2.0 and `selectors` 0.38.0 under MPL-2.0. The Rust `ring` package uses Apache-2.0 and ISC and ships additional notices. The bundled SQLite engine is public domain according to SQLite upstream. The MIT Rust binding carries its own notice. [Mozilla MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) · [Stylo license](https://github.com/servo/stylo#license) · [SQLite copyright](https://www.sqlite.org/copyright.html) |
| Shipped frontend assets | The production build emitted Inter and JetBrains Mono font files. Both installed Fontsource packages include OFL 1.1 notices. The CSS also imports Tailwind CSS, tw-animate-css and the shadcn stylesheet. Include notices for the CSS and any shadcn registry code copied into the repository. [CSS imports](../../src/index.css) · [OFL guidance](https://openfontlicense.org/ofl-faq/) · [shadcn license](https://github.com/shadcn-ui/ui/blob/main/LICENSE.md) |

Reproduce the review with `cargo metadata --locked --manifest-path src-tauri/Cargo.toml --format-version 1` and repeat with `--filter-platform x86_64-pc-windows-msvc`. Run `cargo tree --locked --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc --features tauri/custom-protocol --edges normal` to review the release-feature dependency tree. For the frontend, run `npm exec -- vite build --outDir <fresh-temporary-directory> --sourcemap hidden` and compare JavaScript map sources and emitted font files with the lockfile and CSS imports. The audit source maps stayed in a local temporary directory.

Before publishing Windows installers, verify the bundled third-party copyright and license notices, keep the OFL notices with the fonts, and tell recipients how to obtain the corresponding source of the distributed MPL components. Check those materials against the actual MSI and NSIS artifacts. Confirm the rights to license Tracelyn's own files, including the branding assets, and preserve upstream terms for any imported code. [MPL section 3](https://www.mozilla.org/en-US/MPL/2.0/) · [OFL guidance](https://openfontlicense.org/ofl-faq/)

The review considered MIT for permissive reuse and Apache-2.0 for its express patent grant and more detailed redistribution terms. The owner selected MIT. The third-party requirements above still apply. [Project license](../../LICENSE) · [MIT license](https://opensource.org/license/mit) · [Apache-2.0 license](https://www.apache.org/licenses/LICENSE-2.0)

## TR-0106 Windows installer verification (2026-12-02)

`npm.cmd run tauri -- build --debug --ci --no-sign -- --locked` passed with Rust 1.100.0 and produced fresh Windows MSI and NSIS bundles. WiX Dark 3.14.1.8722 and 7-Zip 26.06 extracted the respective payloads without running the installers. Both application executables are x64 and report `0.1.0`, which matches Cargo, npm and Tauri. The MSI product version and the NSIS setup program's embedded version also report `0.1.0`. Windows verified both installers as unsigned. The published `v1.0.0` tag still differs from the embedded version. [Tauri Windows packaging](https://v2.tauri.app/distribute/windows-installer/) · [Public release](https://github.com/Darkhorse31/Tracelyn/releases/tag/v1.0.0)

| Local artifact under `src-tauri/target/debug/bundle/` | Bytes | SHA-256 |
| --- | ---: | --- |
| `msi/Tracelyn_0.1.0_x64_en-US.msi` | 13,107,200 | `32f29068fbbfcb24f356017e6741242801824a4f0d036e6b94816d6536f2ded2` |
| `nsis/Tracelyn_0.1.0_x64-setup.exe` | 7,916,967 | `ba70429fd339eccd41e7b1e90f1ee0c1f370fe75ae094c1e526b3eaf9fd50584` |

The MSI adds `tracelyn_lib.dll` alongside the application. The MSI application executable's import table has no direct dependency on that DLL. The NSIS payload contains the application and installer support files. The first installer build lacked third-party notice files. The follow-up below verifies the added notices. The install, launch and uninstall walkthrough remains open in a disposable Windows environment. The MSI is configured for a machine-wide install.

The five MPL source archives downloaded from crates.io match the SHA-256 checksums in `Cargo.lock`. For `selectors`, the archive source headers reference MPL-2.0 and the upstream README confirms the license at the revision in the crate metadata. Both Fontsource packages are locked at `5.3.0` and include their own OFL 1.1 `LICENSE` files. [Cargo lockfile](../../src-tauri/Cargo.lock) · [npm lockfile](../../package-lock.json) · [Stylo license declaration at the packaged revision](https://github.com/servo/stylo/blob/572ecba2d1600e7c3d490586692a209faf703baa/README.md#license) · [MPL 2.0 text](https://www.mozilla.org/en-US/MPL/2.0/)

| MPL component | Verified source archive |
| --- | --- |
| `cssparser` 0.37.0 | [crates.io archive](https://static.crates.io/crates/cssparser/cssparser-0.37.0.crate) |
| `cssparser-macros` 0.7.1 | [crates.io archive](https://static.crates.io/crates/cssparser-macros/cssparser-macros-0.7.1.crate) |
| `dtoa-short` 0.3.5 | [crates.io archive](https://static.crates.io/crates/dtoa-short/dtoa-short-0.3.5.crate) |
| `option-ext` 0.2.0 | [crates.io archive](https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate) |
| `selectors` 0.38.0 | [crates.io archive](https://static.crates.io/crates/selectors/selectors-0.38.0.crate) |

Local verification records are under `node_modules/.tracelyn-audit/results/` in `tr0106-win-bundle.json`, `tr0106-notice-inputs.json` and `tr0106-msi-exe-imports.txt`.

### Bundled notice verification

The generated notice covers 370 Rust crates from the Windows x64 build graph, including all 351 normal dependency entries, and 28 npm packages identified from the production JavaScript and stylesheet imports. It includes both OFL font notices, the five MPL source links, and license texts for packaged installer components. For 38 Rust crates whose registry archives lacked suitable license text, the generator retrieved the upstream license at each packaged revision. The separate Rust library copyright report came from toolchain 1.100.0. [Third-party notices](../../src-tauri/windows-notices/THIRD-PARTY-NOTICES.txt) · [Upstream license mapping](../../src-tauri/windows-notices/upstream-licenses.json)

The rebuilt unsigned debug MSI and NSIS each included `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt`, and `RUST-LIBRARY-COPYRIGHT.html` in their application directory. All three files matched the corresponding source by SHA-256 in both packages. The extracted application versions, MSI product version and NSIS setup version agree at `0.1.0`. The notice check passed with the current lockfiles and rejected a changed lockfile and an altered notice in a disposable copy. The frontend lint, build and four tests passed along with all 174 regular Rust tests. The production frontend output contained no source maps.

The local debug bundle evidence is in `node_modules/.tracelyn-audit/results/tr0106-bundled-notices.json`. The install, launch and uninstall check still needs a disposable Windows environment. The previous test account expired, this shell lacks elevation, and Windows Sandbox is unavailable on this host. Repeat the artifact checks after release signing.

The notice directory is excluded from Tailwind's source scan. The compiled CSS matches the pre-notice build byte for byte. Both optimized x64 installers embed the application with the matching stylesheet and report version `0.1.0` in their installer and application metadata. The three notice files in each optimized installer matched the source files by SHA-256. [Stylesheet directive](../../src/index.css) · [Tailwind source detection](https://tailwindcss.com/docs/detecting-classes-in-source-files#ignoring-specific-paths)

The optimized packages were built locally with `npm.cmd run tauri -- build --ci --no-sign -- --locked` on Rust 1.100.0. Windows reported both packages as unsigned. The installer extraction record is in `node_modules/.tracelyn-audit/results/tr0106-release-bundled-notices.json`.

| Local artifact under `src-tauri/target/release/bundle/` | Bytes | SHA-256 |
| --- | ---: | --- |
| `msi/Tracelyn_0.1.0_x64_en-US.msi` | 7,172,096 | `2b91b73dd33bd24e7228463c945ae314e41e5cc55b617e50d61acba834ec468c` |
| `nsis/Tracelyn_0.1.0_x64-setup.exe` | 5,251,359 | `b33f0dbfc0ce268cf280264576574b2cb905cbc7951573addd7a55c87be86f16` |

## TR-0204 Windows installer smoke

The registry and Containers checkpoint rebuilt both unsigned x64 debug packages. Extracted applications reference the current JavaScript and CSS bundles and report `0.1.0`. All three notice files matched by SHA-256 in both packages. Local extraction evidence is in `node_modules/.tracelyn-audit/results/tr0204-debug-bundled-notices.json`.

The Windows workflow builds and tests both unsigned debug installers in a dedicated job on repository pushes. Both formats passed install, executable version, three notice hashes, native window launch with a dedicated WebView2 profile, and removal of the installed executable and notices. The launch check uses the app window and the WebView2 process command line after an earlier hosted run opened both windows but timed out waiting for the loopback browser debugger. The separate bundled WebView2 fixture verifies IPC and frontend behavior with both Kubernetes policies. [Passing installer job](https://github.com/Darkhorse31/Tracelyn/actions/runs/47094954067/job/144213331670) · [Earlier hosted run](https://github.com/Darkhorse31/Tracelyn/actions/runs/47092452507) · [Installer smoke](../../scripts/smoke-windows-installers.ps1)

## Regenerate Windows distribution notices

The Windows bundle installs `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt`, and `RUST-LIBRARY-COPYRIGHT.html` beside the application. The bundle checks the notice digests, both dependency lockfiles, the Cargo license configuration, and the package imports in the main stylesheet. Refresh the notices when dependency locks, bundled npm imports, installer tools, or the release Rust toolchain change. [Tauri Windows resources](../../src-tauri/tauri.windows.conf.json) · [Notice generator](../../scripts/windows-notices.mjs)

Use the release toolchain and locked dependencies. Prepare a new scratch folder for the dependency reports and the Vite build with hidden source maps. Keep the scratch folder outside `dist` and outside the Windows bundle. Use `cargo-about` 0.9.3 from its upstream release. The Windows x64 archive used for this review had SHA-256 `9e2942533ef1c592c4a70bdb384cae1550a3f5fc9ae40379b6662e3d2f16fe02`. [cargo-about release](https://github.com/EmbarkStudios/cargo-about/releases/tag/0.9.3)

```powershell
$noticeWork = Join-Path ([IO.Path]::GetTempPath()) ('tracelyn-notices-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $noticeWork | Out-Null
$noticeSupplements = Join-Path $noticeWork 'supplements'
New-Item -ItemType Directory -Path $noticeSupplements | Out-Null
cargo +1.100.0 fetch --locked --manifest-path src-tauri/Cargo.toml
cargo +1.100.0 about generate --manifest-path src-tauri/Cargo.toml --locked --offline --fail --features tauri/custom-protocol --format json --output-file "$noticeWork/rust.json"
cargo +1.100.0 tree --locked --offline --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-msvc --features tauri/custom-protocol --edges normal --prefix none --format '{p}' | Set-Content -Encoding UTF8 "$noticeWork/rust-tree.txt"
node node_modules/vite/bin/vite.js build --outDir "$noticeWork/frontend" --sourcemap hidden
```

Collect the supplied notice texts in `$noticeSupplements`. The generator uses the upstream license at a crate's packaged Git revision when its archive lacks a license text. Review and update the revision-to-license mapping when a new fallback appears. [Upstream license mapping](../../src-tauri/windows-notices/upstream-licenses.json)

| Name in `$noticeSupplements` | Source |
| --- | --- |
| `RUST-LIBRARY-COPYRIGHT.html` | `share/doc/rust/COPYRIGHT-library.html` beneath the path printed by `rustc +1.100.0 --print sysroot` |
| `WiX-3.14.1.txt` | `LICENSE.TXT` from [WiX 3.14.1](https://github.com/wixtoolset/wix3/releases/tag/wix3141rtm) |
| `NSIS-3.13.txt` | `COPYING` from the [Tauri NSIS 3.13 bundle tool](https://github.com/tauri-apps/binary-releases/releases/tag/nsis-3.13) |
| `nsis-tauri-utils-0.5.3-MIT.txt` | [`LICENSE_MIT` at `nsis_tauri_utils-v0.5.3`](https://github.com/tauri-apps/nsis-tauri-utils/blob/nsis_tauri_utils-v0.5.3/LICENSE_MIT) |
| `tauri-dialog-MIT.txt` | [`LICENSE_MIT` at `dialog-v2.8.3`](https://github.com/tauri-apps/plugins-workspace/blob/dialog-v2.8.3/LICENSE_MIT) |

```powershell
node scripts/windows-notices.mjs --generate "$noticeWork/rust.json" "$noticeWork/rust-tree.txt" "$noticeWork/frontend" $noticeSupplements
node scripts/windows-notices.mjs --check
```

Build the MSI and NSIS with the release toolchain. Extract each package and compare the three included notices against their source files by SHA-256. Confirm that the five MPL source URLs for the current lock resolve to the expected crate archives and that both font notices are present.
