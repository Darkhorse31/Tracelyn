# Tracelyn 2.0 delivery checkpoints

TR-0007 and TR-C000–TR-C011 · Phase 00 review copy · [Roadmap](../../Tracelyn_2.0_Next_Level_Execution_Roadmap.md) · [Cleanup and Refactoring Plan](../../Tracelyn_2.0_Cleanup_and_Refactoring_Plan.md)

## Roadmap assessment

The repository already contains the basis for the roadmap's flagship workflow. Keep the Rust/Tauri/React stack and evolve the existing SSH manager, discovery, log adapters, alerts and incidents. The first product demonstration should take a developer from a failed Nginx request to the affected PM2 or Docker application, show evidence for the probable cause, and verify recovery.

Phases 01–03 prepare the trust, scope and connection model. Phases 04–05 establish stable app identity and evidence. Implement the first 502 case as a vertical slice through Phases 06–07 before broadening rule coverage. Phase 08 attaches website checks to the same evidence and incident. Phase 09 owns release, migration and Windows packaging. Collect design-partner evidence early. Keep AI, MCP, deployments and the hub subject to the roadmap's later gates.

The roadmap's Phase 00–09 estimates add up to roughly 14–19 working weeks if delivered sequentially. That range is a planning estimate. Prioritize the first fixture-backed 502 workflow and update the forecast once the environment and migration risks are measured.

The roadmap enumerates 17 core diagnostic scenarios and sets a minimum of 15 validated scenarios for Phase 06. For planning, carry all 17 in the backlog and report the validated count and any deferred scenarios explicitly. Phase 11 lists Phase 10 while calling AI optional. Proposed interpretation is that MCP depends on the authorized evidence contract and the validated desktop, with AI optional for those tests.

## How the two plans work together

Use the roadmap as the release sequence and the cleanup plan as the engineering specification for reducing scope and retiring code. Ship in small changes, preserving the existing Rust/Tauri/React/TypeScript/SQLite stack and persistent SSH. Keep the cleanup PRs inside the roadmap phases so the live runtime and security gates govern when product work starts.

| Cleanup tickets | Roadmap phase and execution order | Evidence before proceeding |
| --- | --- | --- |
| C0–C1 / TR-C000–001 | Phase 00. Reuse the audit artifacts linked below. Verify the live baseline and backup/restore on a disposable profile. Finish the per-feature dependency, permissions, data and rollback review for removal candidates. | Runtime and restore results recorded. Owner reviews the proposed scope and removal impact. |
| C2 / TR-C002 | Phase 01. Establish repeatable checks, then harden SSH trust, secrets, typed IPC, remote argument handling and the WebView. Enforce read-only behavior by default. | Runtime tests cover trust, native credential storage, default operation denial, and normal WebView workflows. |
| C3–C6 / TR-C003–006 | Phase 02. Gate collector jobs, presence probes and affected IPC in the same backend slice. Migrate routes and consolidate working views afterward. Retire unused IPC and events once callers have moved. | Zero disabled probes, retries or writes. Direct IPC and legacy links honor the policy. Supported flows and history remain accessible. |
| C7–C8 / TR-C007–008 | Phase 02 after gating evidence. Review dead code, dependency changes and versioned storage migrations as separate PRs. | Owner approves deletions after reference checks and backup/restore and rollback tests. |
| C9 / TR-C009 | Phase 03. Measure and tune the existing connection manager, collectors, channels, event batching, and storage behavior against the recorded baseline. | Comparable measurements, bounded work, no duplicate jobs, and reconnect/shutdown tests. |
| C10–C11 / TR-C010–011 | Run targeted regression and documentation checks in each cleanup PR. Carry the full Windows release matrix, packaging and release sign-off into Phase 09. | Passing supported-platform evidence, known limitations, and reviewed release docs. |

### Proposed decisions for owner review

| Area | Proposed direction |
| --- | --- |
| Navigation | Start with the roadmap's eight primary destinations. Put Diagnostics inside applications and incidents. Keep Integrations and Help accessible as utility destinations. Revisit prominence after usability tests. |
| Retired features | Defer Kubernetes, Kafka, RabbitMQ, HAProxy, and security administration as planned. Also defer custom dashboards and scheduled digests per the cleanup plan. Keep existing records, normal alert delivery, manual exports, Nginx evidence, Docker data and core dependencies. |
| App and server context | Reuse existing database, Redis, request and network views. Use server-scoped evidence until Phase 04 establishes the relationship to an app. Preserve listening-socket evidence for app discovery when the Security dashboard is gated. |
| Optional integrations | Make tracing opt-in and gate the existing SSH file detection and polling path. The audited app reads OTLP export files. Adding a receiver is outside cleanup scope. Caddy and Traefik require validated demand and an enabled integration. [Architecture inventory](architecture.md) |
| Collector timing | Treat the proposed intervals in both plans as starting values. Use fixture measurements to set defaults and verify disabled integrations issue zero feature-specific probes, including probes in shared presence commands. |
| Preservation and approval | Back up and restore a disposable profile before the first migration. Preserve saved profiles, trust entries, keychain references and history through route and capability changes. Approve destructive changes individually after their dependency and rollback evidence is reviewed. |

## Phase 00 evidence

| Ticket | Evidence | Gate |
| --- | --- | --- |
| TR-0001 | [Architecture inventory](architecture.md) | Source map ready for review |
| TR-0002 | [Build and test baseline](build-baseline.md) | Frontend, all 157 Rust tests, both mocked UI suites and debug packaging passed. Isolated desktop startup pending. |
| TR-0003 | [Feature matrix](feature-matrix.md) | Shared retirement dependencies and rollback checks documented. Proposed scope awaits owner review. |
| TR-0004 | [Security review](security.md) | Release blockers identified in source |
| TR-0005 | [Runtime baseline](runtime-baseline.md) | Guest workloads and native startup, SSH, PM2 discovery, logs and disconnect passed. Offline profile restore passed. Native reopen and remaining live measurements are open. |
| TR-0006 | [Issue backlog](issues.md) | Issues prioritized with evidence and acceptance tests |
| TR-0007 | This delivery plan | Ready for review |

## PR sequence after Phase 00 approval

| Order | Scope and prerequisites | Acceptance and rollback |
| --- | --- | --- |
| PR-01 | TR-0105 / AUD-08. Lock CI tooling, add repeatable frontend and Rust checks, and remediate locked dependency vulnerabilities for the Windows baseline. | Clean locked install, frontend and Rust checks, both lockfile audits, documented packaging smoke. First hosted run remains open. |
| PR-02a | TR-0101 / AUD-01. Typed SSH trust, confirmation before first authentication, safe rotation and consistent handling across connection, setup and Ops. | First contact, cancellation, mismatch, persistence failure and reconnect pass on a disposable host. Preserve existing trusted fingerprints. |
| PR-02b | TR-0102 / AUD-04. Verify Windows keyring and stage profile/secret changes with recovery. | Create/update/delete, native persistence, failure handling and retry pass. Preserve existing keychain identifiers and back up the test profile. |
| PR-02c | TR-0103/0104 / AUD-02/03. IPC scoping, safe remote argument construction, CSP and least privilege, split by concern for review. | Unknown and cross-server IDs rejected, default diagnostic paths read-only, required WebView flows pass. Allowlist changes remain individually reversible. |
| PR-02d | TR-0106. Add policy and contribution docs after dependency review and an owner license decision. | Approved license and documented security reporting and supported versions. |
| PR-03/04 | TR-0201–0206 / AUD-05/09. Integration registry and backend gating, then route migration and state UX. | Zero disabled probes, legacy navigation coverage, upgrade and rollback on existing profile. Preserve history and test shared dependencies. |
| PR-05 | TR-0301–0306 / AUD-06. Make monitoring transport lifecycle and collection bounds explicit. | Network interruption, recovery, trust/auth termination, 5/20-host bounded soak and no duplicate jobs. Keep compatibility with old frontend payloads during rollout. |
| PR-06 onward | TR-0401–0906. App identity, evidence, first 502 rule, incidents and reports, website checks, then broader coverage and release. | Demonstrate the end-to-end 502 case and recovery. Pass phase fixtures, sanitized export, migration, packaging and release gates before delivery. |

## Current implementation checkpoint

On 2026-11-30 the owner asked to move ahead while the Phase 00 runtime gate remains open. PR-01 / TR-0105 added the reusable TypeScript check and Windows build-and-test workflow. The owner then asked to continue with PR-02a / TR-0101. Feature retirement, storage changes and release still follow the roadmap's individual review gates. [Windows CI](../../.github/workflows/windows-ci.yml) · [Runtime baseline](runtime-baseline.md)

PR-02a uses an explicit fingerprint review before the first connection and typed confirmation for rotation. Every new SSH session uses the shared verification path. The approval command completes a credential-free key exchange with the reviewed key, then saves it only if the previous pin still matches the review. Existing fingerprint entries remain compatible. Native desktop verification on a disposable profile remains open. [SSH session](../../src-tauri/src/ssh/session.rs) · [Trust store](../../src-tauri/src/ssh/host_keys.rs)

Local verification passed on Windows with `cargo test --locked --manifest-path src-tauri/Cargo.toml` and `npm run build`. The 160 Rust tests include a loopback SSH listener that counts authentication attempts and rotates its key, plus cases for legacy pins and a failed replacement. The browser smoke used the compiled frontend and mocked Tauri IPC to cover first contact, cancellation, typed rotation, reconnect, the Add Server test retry, and a trust event racing an older status response. [Progress log](../progress.md)

The owner asked to continue with PR-02b / TR-0102. Profile writes use atomic replacement and publish the staged profile after Windows Credential Manager succeeds. When a write fails partway through, Tracelyn restores the previous credentials. If immediate restoration fails, the running app retains the rollback state in memory and retries it before the next credential access. Existing entry names and blank-edit behavior stay compatible. [Profile lifecycle](../../src-tauri/src/commands/profiles.rs) · [Credential storage](../../src-tauri/src/secrets/mod.rs)

Profile removal commits the credential cleanup and records the server ID for SQLite cleanup. The database deletion is transactional and can resume after restart. A forced exit during a credential change is a separate upgrade and recovery gate because credential rollback state lives in memory. [Infrastructure cleanup](../../src-tauri/src/infra/mod.rs) · [Roadmap](../../Tracelyn_2.0_Next_Level_Execution_Roadmap.md)

Windows verification passed with 166 locked Rust tests and the production frontend build. The native credential test backed up and reloaded a disposable profile, forced config replacement to fail with a Windows file lock, and verified the original credentials before retrying edit and removal. Synthetic faults exercised vault unavailability, a failed rollback and SQLite cleanup after config reload. Playwright with mocked IPC verified edit retry, profile retention after a removal error, and the deferred cleanup message in Settings. The next ticket is TR-0103, starting with server and app validation and the default read-only paths. [Progress log](../progress.md)

The owner asked to continue with TR-0103. Rust now checks saved server membership for live server commands and uses the server-scoped app cache or registry for app writes, log subscriptions, and tracing. App merges validate every target before an atomic SQLite update. Operations and terminal input share the existing explicit Operations Mode gate. Incident and audit history retain their existing local access after server removal. [Application IPC](../../src-tauri/src/commands/apps.rs) · [Tracing IPC](../../src-tauri/src/commands/insight.rs) · [Operations IPC](../../src-tauri/src/commands/ops.rs)

Discovery and log following run with the SSH account's existing permissions. PM2 discovery checks for an active RPC socket and quotes the discovered home. Nginx discovery reads standard readable config files in bounded chunks. It can miss custom include locations and config the SSH account cannot read. Setup still lists existing sudo permissions separately. [Discovery](../../src-tauri/src/apps/discover.rs) · [Log following](../../src-tauri/src/logs/follow.rs) · [Nginx configuration reads](../../src-tauri/src/webserver/mod.rs)

The Windows suite passed all 172 locked Rust tests, including handler logic on isolated profiles and in-memory SQLite. The Windows debug build and production frontend build passed. Playwright with mocked IPC verified that app edits retain discovered log source types and the Logs view displays subscription errors. The Windows MSVC build now links the Common Controls v6 manifest into unit-test executables. Native WebView dispatch and live restricted-host workflows remain open. TR-0104 starts with the CSP and capability inventory. [Boundary tests](../../src-tauri/src/commands/tests.rs) · [Windows build](../../src-tauri/build.rs) · [Progress log](../progress.md)

On 2026-12-01 the owner asked to continue with TR-0104. Production uses a deny-by-default CSP and bundled scripts, styles, fonts and images. Runtime inline styles support Sonner and xterm, while Vite’s inline script and reload exceptions apply to the loopback development policy. Windows desktop navigation uses the exact app origin, and the main WebView denies new windows. The capability grants event listen and unlisten, theme switching and file picker opening. Rust sends Windows alerts, and the unused opener plugin was removed. [Tauri configuration](../../src-tauri/tauri.conf.json) · [Main WebView capability](../../src-tauri/capabilities/default.json) · [Tauri CSP](https://v2.tauri.app/security/csp/) · [Tauri capabilities](https://v2.tauri.app/security/capabilities/)

All 174 regular Rust tests passed. The Windows WebView2 fixture passed with development and bundled assets using the same window and command configuration as the application. It exercised the expected IPC, event, theme, file picker and download flows and verified denial of unauthorized plugin operations, remote requests, external navigation and pop-ups. The installed MSI/NSIS smoke remains open. The next implementation checkpoint is the remaining TR-0105 hygiene and dependency review. [Verification steps](build-baseline.md#tr-0104-windows-webview-verification) · [Smoke driver](../webview-smoke.cjs)

On 2026-12-01 the owner asked to continue TR-0105 without a remote test server. The Windows workflow adds frontend lint and tests, Clippy, and both lockfile audits. Rustfmt reports the existing differences as an advisory check. npm and RustSec now report zero vulnerabilities. The dependency remediation includes upgraded SSH and bundled SQLite libraries. The SSH upgrade keeps bare-key pinning and the SHA-2 policy for RSA host keys. Existing platform and feature scope approvals still apply. [Local build evidence](build-baseline.md#tr-0105-project-hygiene-and-dependency-audit-2026-12-01)

The clean frontend build and tests, 174 Rust tests in both build modes, and the native bundled WebView2 smoke passed locally. Hosted Windows CI and installed MSI/NSIS verification remain open. TR-0106 begins with the dependency-license review and requires the owner's project license approval. [Progress log](../progress.md)

TR-0106 reviewed the license declarations for all 372 locked npm entries and 612 locked Cargo dependencies. The Windows checks identified MPL source requirements and OFL font notices for release packaging. On 2026-12-02, the owner approved MIT for Tracelyn and named Prateek Kumar as the copyright holder. The root license and npm and Cargo metadata record the approval. The contributor guide and Windows release policy are in place. On 2026-12-03, the owner enabled private reporting and asked to continue. GitHub's API confirmed the setting and the public Advisories page displayed the private reporting button. The repository security policy is ready for the source checkpoint. [Dependency-license review](build-baseline.md#tr-0106-dependency-license-review-2026-12-01) · [Project license](../../LICENSE) · [Contributor guide](../../CONTRIBUTING.md) · [Security policy](../../SECURITY.md)

### TR-0106 contributor and security policies

**Supported releases.** The README identifies the latest verified Windows x64 release by both release tag and executable version. The only published desktop release is currently `v1.0.0`. The tagged manifests and the downloadable executable both report `0.1.0`. The downloaded executable matched GitHub's published asset digest and Windows reported it as unsigned. [Windows release policy](../../README.md#supported-windows-release) · [GitHub release](https://github.com/Darkhorse31/Tracelyn/releases/tag/v1.0.0)

**Private reporting.** The policy links to the repository's Advisories page and asks users to report suspected vulnerabilities privately. It requests the affected release or commit, Windows version, observed behavior, impact and sanitized fixture details. Verification covered the API setting and the visible reporting link. [Tracelyn Security Advisories](https://github.com/Darkhorse31/Tracelyn/security/advisories)

**Contributor setup.** The root guide now documents Windows prerequisites, locked builds and tests, and the information to include in bug reports and pull requests. [Contributor guide](../../CONTRIBUTING.md)

The current Windows checkout passed frontend lint, four frontend tests, TypeScript and the production build, and all 174 regular locked Rust tests during this review. [Windows build baseline](build-baseline.md#tr-0105-project-hygiene-and-dependency-audit-2026-12-01)

Before the next public release, verify the release tag, Windows executable version and project manifests together. The current version test covers the project manifests and lockfiles. The release check must also read the finished artifact's version metadata. Confirm third-party notices and source access on the actual Windows installers. [Version test](../../tests/frontend.test.mjs) · [Dependency-license review](build-baseline.md#tr-0106-dependency-license-review-2026-12-01)

On 2026-12-02, Windows bundling added the project license, third-party notices and Rust library copyright report. The unsigned debug and optimized MSI and NSIS packages contained the three files with matching SHA-256 digests and embedded application version `0.1.0`. The packaged text includes the OFL notices and the verified MPL source locations. Release signing and the live installer walkthrough remain open. [Installer verification](build-baseline.md#bundled-notice-verification)

### TR-0203 infrastructure registry checkpoint

On 2026-12-03 the owner asked to continue after enabling private reporting. The first backend registry slice centralizes infrastructure collector IDs, snapshot order and SSH polling intervals. It gives the Kubernetes worker and shared presence command one policy and applies the same policy to snapshot and diagnostic reads. The disabled policy reports an explicit message using the existing `not_configured` response, skips the worker and omits the `kubectl` and `k3s` presence checks. Docker collection and cached Kubernetes records are preserved. The shipped default remains enabled until the feature scope review. [Infrastructure registry](../../src-tauri/src/infra/registry.rs) · [Collector tests](../../src-tauri/src/infra/tests.rs)

The locked Windows suite passed 176 regular Rust tests. The bundled WebView2 smoke verified snapshot filtering and ordering for Docker, Kubernetes and an unknown collector ID, plus refresh on a disconnected synthetic profile. The default scheduler and presence inputs match the baseline. A restricted-host run with command counts remains the acceptance gate for the activated default-off pilot. [WebView smoke](../webview-smoke.cjs)

The next slice gives disabled collectors a dedicated `disabled` snapshot phase. The Containers page explains the disabled state without a sample timestamp. Containers and the Overview summary exclude disabled rows from their resource and attention counts. The browser checks cover the totals, Docker pagination and refresh alongside disabled Kubernetes in both themes. Native WebView2 checks query and refresh a disposable profile with both Kubernetes policies. The feature scope decision remains open. [Containers rendering](../../src/components/infra/resource-panel.tsx) · [Browser checks](../infra-ui-check.mjs)

The production worker loop can now be tested with a recording sampler. With the Kubernetes policy disabled, the loop returned before sampling or waiting for refresh. The same test recorded Docker sampling on startup and again after a refresh generation change. The locked suite passed 177 regular Rust tests. Restricted-host command counts remain open. [Worker-loop test](../../src-tauri/src/infra/remote.rs)

GitHub Windows CI passed on PR #3 at `df63173` and on its merged `main` commit `8acb7a6`. The checkpoint branch now also triggers Windows CI on push so future backup checkpoints receive hosted validation. [PR #3 Windows CI](https://github.com/Darkhorse31/Tracelyn/actions/runs/47086696842) · [Merged Windows CI](https://github.com/Darkhorse31/Tracelyn/actions/runs/47086740876)

The hosted Windows debug installer smoke passed for MSI and NSIS at `5ed2abc`. It verified installed version `0.1.0`, notice hashes, launch into a Tracelyn window with its own WebView2 process, and uninstall. Repeat the checks with signed candidates as part of the Phase 09 release walkthrough. [Installer verification](build-baseline.md#tr-0204-windows-installer-smoke)

### TR-0205 profile preservation baseline

A disposable profile test copied release-format configuration, saved SSH trust and a SQLite rollup seeded with the `v1.0.0` table definition. The current loaders kept the server ID, SSH key-file and credential account references, and saved SSH fingerprint. The metrics startup and query returned the same rollup on both opens of the restored copy. All 178 regular Rust tests passed on Windows. The test covers the credential identifier and samples one historical table. Signed installer upgrade, Windows Credential Manager recovery after forced exit and the full migration and rollback matrix remain open. [Release tag](https://github.com/Darkhorse31/Tracelyn/tree/v1.0.0) · [Profile regression test](../../src-tauri/src/commands/tests.rs)

### Proposed first cleanup after the security foundation

Use Kubernetes as the first default-off integration. Gate its worker and the Kubernetes checks inside the shared presence probe in one change. Apply the same policy to snapshot requests and manual refresh so older links cannot start work or show misleading loading states. Keep Docker active on the shared Containers route and preserve stored settings. Verify zero Kubernetes probes during startup, background polling and manual refresh, with Docker still working. Use the same approach for queues and HAProxy once this pilot passes. [Retirement dependencies](feature-matrix.md)

## Owner checkpoints

- Review the Phase 00 source findings and default-scope proposal. Complete the restricted-user runtime baseline on a disposable fixture before closing Phase 00.
- Approve the first implementation PR after the audit review. Approve changes that remove a capability or choose a license before those changes are made.
- At each PR and phase checkpoint, report what changed, which checks ran, any remaining evidence gaps, and the next ticket. Track issues against their evidence and hold release when a required gate is open.
- Validate demand with at least five design partners before widening the feature scope. Record the first incident workflow and measure it against a manual SSH walkthrough.
