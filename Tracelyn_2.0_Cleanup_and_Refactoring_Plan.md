# Tracelyn 2.0 — Cleanup and Refactoring Plan

**Document:** Standalone engineering execution specification  
**Date:** 25 November 2026  
**Priority:** P0 — complete before major new feature development  
**Companion:** `Tracelyn_2.0_Next_Level_Execution_Roadmap.md`  
**Suggested branch:** `refactor/tracelyn-2.0-cleanup`

## 1. Objective and product boundary

Transform Tracelyn from a broad infrastructure monitoring suite into an open-source, agentless production debugging application for full-stack developers, freelancers, small agencies and SaaS teams managing Linux VPS servers.

**Core workflow:** Connect → Discover → Monitor → Detect → Diagnose → Resolve.

Preserve Rust, Tauri, React, TypeScript, SQLite and the persistent SSH connection architecture. Reduce navigation complexity, unnecessary remote requests, inactive collectors, maintenance overhead and security exposure. Do not rewrite working modules merely to reorganize the product.

Tracelyn is not a hosting panel, deployment platform, enterprise APM suite, Kubernetes administration tool, security management suite or full website testing platform. Browser-based testing remains a separate future product.

### Decision policy

| Decision | Meaning |
|---|---|
| KEEP | Preserve behavior and regression-test it. |
| IMPROVE | Preserve capability, fix reliability and improve workflow. |
| MOVE | Reuse implementation in a contextual page; remove redundant navigation. |
| OPTIONAL | Disabled or inactive by default; activate only when configured or supported. |
| DEFER | Exclude from supported 2.0 scope and disable its runtime lifecycle. |
| DELETE CANDIDATE | Permanently remove only after verified dependency, migration and rollback review and owner approval. |

Removing a menu item is not equivalent to removing a feature. Check routes, IPC commands, event listeners, collectors, scheduled jobs, storage, permissions, tests and documentation. Preserve existing saved servers, credentials and compatible history. Never silently discard user data.

## 2. Feature cleanup matrix

### 2.1 Remove from default product scope

| Feature | Decision | Reason / required action |
|---|---|---|
| Kubernetes / K3s | DEFER | Different initial customer segment; disable discovery, polling, UI and dedicated IPC. |
| Kafka | DEFER | Outside core VPS troubleshooting; stop collectors and dedicated analytics. |
| RabbitMQ | DEFER | Outside initial scope; stop collectors and queue-specific UI. |
| HAProxy management | DEFER | Advanced load balancing; preserve any shared proxy utilities. |
| Fail2Ban management | DEFER | Security administration is outside scope; do not change remote configuration. |
| Pending OS updates / OS administration | DEFER | Not a server administration product; remove update polling and controls. |
| SSH authentication analytics | DEFER | Remove dedicated analytics, not SSH authentication or host verification. |
| Advanced queue analytics | DEFER | Consolidate or disable dedicated views and storage jobs. |
| Advanced database replication analytics | DEFER | Keep basic database health; preserve reusable parsers. |
| Custom intelligence dashboards | DEFER | Preserve actionable incident and anomaly logic. |
| Scheduled digest reports | DEFER | Preserve normal alert delivery and manual incident exports. |
| Unrestricted remote operations | DISABLE | Read-only default; no arbitrary privileged or AI-generated commands. |

Archive deferred implementations in version control or isolate behind a disabled feature boundary while the audit is underway. Delete only verified dead code after approval. Do not introduce an unnecessary plugin framework solely to retain dormant features.

### 2.2 Consolidate existing pages

| Current feature | Destination |
|---|---|
| Redis | Applications → Dependencies |
| Databases | Applications → Dependencies / Servers → Services |
| Slow queries | Application → Database details |
| API endpoints | Application → Requests |
| Web traffic | Application → Requests |
| Service map | Application → Dependencies |
| Errors | Application → Errors; relevant groups in Incidents |
| Containers | Servers → Services; application runtime details |
| Disk capacity | Servers → Resources |
| Cron jobs | Servers → Services |
| Listening ports / sockets | Servers → Network |
| Certificates and uptime | Websites |
| Terminal | Server details (explicit operations mode) |
| Audit | Settings → Audit history |
| Intelligence | Incidents and Diagnostics |
| Setup guide / How it works | Help / onboarding |

Reuse existing components, APIs and queries where appropriate. Retain or redirect old routes only when safe and meaningful; unsupported routes should resolve to a clear unavailable page without starting collectors.

### 2.3 Optional integrations

| Capability | Default behavior | Activation |
|---|---|---|
| OpenTelemetry / OTLP receiver | Off; no listener started | Explicit configuration and access controls |
| Distributed tracing / trace waterfall | Hidden | Configured tracing integration |
| Latency heatmaps | Hidden | Application advanced tab when data exists |
| Caddy / Traefik | No recurring polling when absent | Supported capability discovery or user configuration |
| Advanced disk forecasting | On demand | Server resources |
| Remote terminal | Off by default | Explicit user-enabled operations mode |
| Remote service restart | Off by default | Scoped permission, confirmation and audit event |

### 2.4 Preserve and regression-test

| Capability | Direction |
|---|---|
| Persistent SSH and multiple servers | KEEP; reuse authenticated transports, isolate server state. |
| Application discovery | IMPROVE; map domains, processes, ports and dependencies with evidence. |
| PM2, Docker, systemd | KEEP / IMPROVE; health, exits, restarts and logs. |
| Nginx, Apache | KEEP / IMPROVE; proxy and request errors, domain mapping. |
| PHP-FPM where supported | KEEP / IMPROVE; relevant service and socket health. |
| CPU, RAM, swap, disk, processes | KEEP; expose actionable resource pressure. |
| Network diagnostics | KEEP; contextual advanced metrics. |
| PostgreSQL, MySQL/MariaDB, MongoDB, Redis | KEEP; basic health, connectivity and application-relevant signals. |
| Live logs and application errors | IMPROVE; cross-service search, bounded storage and grouping. |
| SSL and website uptime | KEEP / IMPROVE; correlate failures with application health. |
| Anomaly detection, incidents, alerts | KEEP / IMPROVE; actionable findings and deduplication. |
| Local metric history | KEEP; explicit retention and migration. |
| Credential protection and audit history | KEEP / HARDEN; security is non-negotiable. |

## 3. Frontend and navigation cleanup

The previously reviewed sidebar had approximately 25 destinations. Target 11 primary destinations, subject to usability testing.

```text
TRACELYN
├── WORKSPACE
│   ├── Overview
│   ├── Servers
│   ├── Applications
│   └── Websites
├── TROUBLESHOOTING
│   ├── Logs
│   ├── Incidents
│   └── Diagnostics
├── MONITORING
│   └── Alerts
└── SYSTEM
    ├── Integrations
    ├── Settings
    └── Help
```

Overview emphasizes active incidents and an Investigate action. Application details expose health, diagnosis, logs, requests, errors and dependencies. Server details expose resources, services and networking. Optional modules appear only when enabled and supported. During cleanup, do not expose empty placeholder pages as finished features; wire existing functionality first and gate unfinished pages.

### Frontend implementation requirements

- Inventory route definitions, lazy imports, navigation entries, page titles, links, permissions and feature flags.
- Consolidate shared tables, charts, filters and log views instead of copying them into new pages.
- Unsubscribe Tauri listeners and clear timers on unmount; verify development StrictMode behavior does not duplicate subscriptions.
- Avoid unnecessary rendering; batch or throttle high-frequency updates where appropriate.
- Preserve selected server/application context and accessible loading, empty, stale, disconnected, unsupported and permission-denied states.
- Remove dead assets, components and imports only after checking references and tests.

## 4. Backend, IPC and collector cleanup

```text
Persistent SSH transport (per server)
    → Capability discovery
    → Collector scheduler
        → System metrics / processes
        → Application status / proxy signals
        → Supported database health
        → Relevant logs
    → Normalized local data and events
```

| Area | Required change |
|---|---|
| Deferred collectors | Stop initialization, polling, retries, scheduled jobs and unnecessary writes. |
| Capability detection | Activate only supported integrations; cache results with explicit refresh or bounded rediscovery. |
| Optional integrations | Off means no listener, poller, background writes or reachable privileged action. |
| Duplicate collectors | Consolidate shared SSH commands and publish reusable snapshots. |
| Scheduler | One logical job per server/collector; bounded concurrency, timeouts, cancellation and backoff. |
| Persistent SSH | Preserve transport reuse; use controlled channels and reconnect only when necessary. |
| IPC | Inventory command registrations and callers; remove dead commands after review; enforce authorization in Rust, not just UI. |
| Events | Remove unused publishers/subscribers; scope events to the correct server. |
| Disconnect/shutdown | Cancel tasks, close channels and mark previous data stale. |
| Storage | Stop writes for deferred modules; preserve existing records until approved migration/retention. |
| Dependencies | Remove verified unused npm and Cargo dependencies; regenerate lockfiles using the normal package managers. |

A server running only PM2, Nginx and PostgreSQL must not repeatedly poll Kafka, Kubernetes or RabbitMQ. Prove this through scheduler/SSH command instrumentation on disposable test hosts, not through UI inspection alone.

## 5. Performance cleanup

| Area | Audit / improvement |
|---|---|
| SSH | Transport reuse, bounded concurrency, per-command timeout and output limits. |
| Collection | Eliminate duplicate refresh loops; back off failing or disconnected hosts. |
| React / charts | Profile render frequency; update only relevant data. |
| Application discovery | Cache results; avoid unnecessary full discovery. |
| Logs | Bounded buffers, batch inserts, rotation/reconnect handling. |
| SQLite | Review indexes and query plans; bounded retention; avoid unneeded writes. |
| IPC | Batch compatible events; measure payload size and frequency. |
| Lifecycle | No leaked tasks, timers, listeners or SSH channels after disconnect/shutdown. |

### Proposed configurable collection intervals

| Data | Starting interval |
|---|---|
| CPU / RAM | 5 seconds |
| Network / disk I/O | 10 seconds |
| Application status | 10 seconds |
| Process information / Docker metrics | 15 seconds |
| Disk usage / database health | 60 seconds |
| Website health | 60 seconds |
| Application discovery | 120 seconds, subject to capability caching |
| SSL certificates | 6 hours |
| Logs | Streaming on demand or within explicitly enabled bounded collection |

These are starting defaults, not validated performance targets. Avoid overlapping runs; stagger jobs across hosts. Benchmark 1, 5 and 20 test servers where feasible under comparable conditions. Capture desktop CPU/RAM, SSH commands/minute, channels/connections, network traffic, SQLite growth, log throughput and collection latency before and after. Explain regressions or unavailable measurements; do not fabricate improvements.

## 6. Security cleanup — release blockers

Prior public review reported `security.csp: null` in Tauri configuration. Reconfirm against the current local commit before changing it. Removing the Security dashboard does not remove application security requirements.

| Task | Priority |
|---|---|
| Restrictive tested CSP, including only required application resources | P0 |
| Tauri capabilities/permissions and backend IPC authorization review | P0 |
| Validate arguments, remote paths, ports and command construction | P0 |
| SSH host fingerprint verification and changed-key warning | P0 |
| OS keychain storage; no plaintext secrets in SQLite, exports or logs | P0 |
| Read-only monitoring without mandatory root; document least privilege | P0 |
| Disable arbitrary remote operations by default | P0 |
| Explicit approval and audit for allowed state-changing commands | P0 |
| Redact tokens/passwords and sensitive data in diagnostics | P0 |
| Dependency vulnerability review and critical issue remediation | P0 |
| Cross-platform credential store validation for each supported release | P0 for that platform |
| Signed binaries, provenance and vulnerability reporting policy | P1; release trust requirements to be agreed |

Use allowlisted read-only collectors; do not equate an SSH session with unrestricted permission. Docker socket access can itself be highly privileged; document access implications. Treat remote log contents as untrusted data. Future AI and MCP integrations must not execute arbitrary commands or receive secrets.

## 7. File-level review map

Paths below derive from prior public-source discussion and the proposed architecture. Verify existence, ownership and current references in the local checkout; some paths may have changed or may be proposed boundaries rather than actual files.

### Frontend

| Path | Action |
|---|---|
| `src/App.tsx` | Inventory and consolidate routes. |
| `src/components/layout/app-sidebar.tsx` | Simplify navigation and feature visibility. |
| `src/components/layout/app-shell.tsx` | Update titles, context and layout. |
| `src/pages/infra/infra-page.tsx` | Remove deferred panels from default product. |
| `src/pages/redis-page.tsx` | Merge reusable content into dependency details. |
| `src/pages/slow-queries-page.tsx` | Merge into database details. |
| `src/pages/web-traffic-page.tsx` | Reuse in application Requests. |
| `src/pages/apm-endpoints-page.tsx` | Reuse in Requests when data available. |
| `src/pages/service-map-page.tsx` | Reuse in Dependencies. |
| `src/pages/traces-page.tsx` | Gate optional APM. |
| `src/pages/errors-page.tsx` | Integrate with application errors and incidents. |
| `src/pages/intel/` | Preserve actionable incident and anomaly functionality. |
| `src/pages/ops/` | Consolidate controlled terminal and audit history. |
| `src/pages/app-detail-page.tsx` | Prepare application-centric workflow. |
| `src/components/` | Verify unused components before deletion. |

### Rust and configuration

| Path | Action |
|---|---|
| `src-tauri/src/lib.rs` | Inventory startup tasks and IPC registrations. |
| `src-tauri/src/infra/` | Disable deferred collectors. |
| `src-tauri/src/collectors/` | Review scheduler and duplicate collection. |
| `src-tauri/src/connection/` | Preserve and harden persistent SSH. |
| `src-tauri/src/insight/` | Separate optional tracing from core monitoring. |
| `src-tauri/src/intel/` | Preserve incidents and anomalies. |
| `src-tauri/src/ops/` | Restrict remote operations and audit. |
| `src-tauri/src/commands/` | Review unused IPC handlers and validation. |
| `src-tauri/src/storage/` | Review schemas, retention and migrations. |
| `src-tauri/src/diagnostics/` | Preserve existing checks; prepare root-cause work. |
| `src-tauri/src/secrets/` | Verify secure credentials and platform support. |
| `src-tauri/tauri.conf.json` | CSP and release metadata. |
| `src-tauri/capabilities/` | Review capability grants. |
| `src-tauri/Cargo.toml` / lockfile | Dependency, feature and platform review. |
| `package.json` / lockfile | Dependency cleanup and verified test scripts. |

Never delete a directory based on its name alone.

## 8. Repository and documentation cleanup

- Rewrite `README.md` around agentless production debugging; include installation, supported platforms, permissions, limitations, screenshots and a quick-start example.
- Add or verify `LICENSE` after owner approval and dependency license review. Do not call a public repository open source until an appropriate license is present.
- Add `CONTRIBUTING.md`, `SECURITY.md`, `CHANGELOG.md`, `CODE_OF_CONDUCT.md`, `ROADMAP.md`, issue/PR templates and CI workflows.
- Synchronize release versions across relevant manifests and documentation. Remove obsolete assets and instructions. Update repository description, topics and website where authorized.
- CI must run actual frontend type checks/build/tests and Rust formatting/lint/build/tests as appropriate. Verify commands against installed tooling rather than inventing a passing script.

## 9. Execution phases and PR sequence

Implement one reviewable phase at a time. This cleanup expands the audit, security, UI and collector work in the existing execution roadmap; it does not replace the entire Tracelyn 2.0 roadmap.

| Phase / ticket | Deliverable | Exit gate |
|---|---|---|
| C0 / TR-C000 | Record commit, create cleanup branch, baseline build and safe test environment | Reproducible baseline; pre-existing failures recorded; backup/restore procedure verified. |
| C1 / TR-C001 | Complete feature, routes, IPC, job, storage and dependency inventory | Every removal has owner-approved classification and impact map. |
| C2 / TR-C002 | Critical security fixes | CSP, credentials, host trust, read-only and IPC tests pass or release is blocked. |
| C3 / TR-C003 | Disable unnecessary collectors and jobs | Test logs show no deferred polling/writes; supported collectors still work. |
| C4 / TR-C004 | Simplify sidebar, routes and contextual links | Navigation works; hidden features cannot be invoked through stale links. |
| C5 / TR-C005 | Consolidate application/server pages | Preserved functionality accessible in context; regression tests pass. |
| C6 / TR-C006 | Restrict or remove unused IPC, events and operations | No orphaned callers; unauthorized/disabled operations rejected. |
| C7 / TR-C007 | Remove verified dead code | Approved dependency evidence; no shared utilities or user data lost. |
| C8 / TR-C008 | Dependency and storage cleanup | Builds pass; versioned migrations and restore tested; lockfiles consistent. |
| C9 / TR-C009 | Performance optimization | Comparable baseline/after report; explain regressions. |
| C10 / TR-C010 | End-to-end regression and security testing | Acceptance checklist complete on supported test environments. |
| C11 / TR-C011 | Documentation, changelog and release readiness | Accurate supported-scope docs; outstanding blockers explicit. |

### Removal inventory template

For each feature record: feature ID, decision, rationale, current route/component, Rust command, collector/job, event publisher/subscriber, storage tables, permissions, shared dependencies, existing user configuration, migration/data-retention plan, tests, rollback and approval status. Mark findings VERIFIED, REPRODUCED, SUSPECTED or PROPOSED.

## 10. Migration, rollback and testing policy

- Use a clean branch from the verified baseline; preserve unrelated working-tree changes and never force-push or reset user work.
- Back up test SQLite data and validate schema upgrades on a copy. Never copy keychain secrets into plaintext backups. Preserve existing saved servers and compatible data.
- Separate destructive code deletion and database migrations from UI consolidation where practical. Prefer reversible changes; document restore steps if schema rollback is unsupported.
- Test on disposable Linux VPS/container/VM fixtures with controlled PM2, Docker, systemd, Nginx, Apache and database services. Do not use production hosts without explicit authorization.
- Record commands, commit SHA, environment, outputs, skipped tests and failure reasons. Do not mark a phase complete based on unexecuted tests.

## 11. Cleanup acceptance checklist

- [ ] Frontend build, TypeScript check, lint and applicable tests pass.
- [ ] Rust build, applicable lint/format and tests pass.
- [ ] Existing saved servers, secure credentials and compatible metric history survive upgrade.
- [ ] Persistent SSH connection reuse, reconnect, cancellation and multi-server isolation work.
- [ ] PM2, Docker, systemd, Nginx and supported database discovery/health remain functional.
- [ ] Live logs, website availability, SSL, alerts and incident functionality remain functional where previously supported.
- [ ] Deferred collectors, listeners, retries and unnecessary writes do not run.
- [ ] Disabled operations cannot be triggered through direct IPC or stale UI routes.
- [ ] Optional tracing is inactive by default and only starts with configuration.
- [ ] Security tests cover host identity, credential redaction, IPC validation and remote operation restrictions.
- [ ] No unapproved destructive database migration or data loss.
- [ ] CPU, RAM, SSH request frequency and storage growth measured against baseline, or measurement blockers documented.
- [ ] Disconnect/shutdown leaves no unintended background tasks.
- [ ] Documentation matches actual supported features and limitations.
- [ ] Owner has reviewed deletion candidates and accepted remaining risks.

## 12. What to build only after cleanup

| Priority | Capability |
|---|---|
| P0 | Application dependency mapping with confirmed/inferred/manual confidence. |
| P0 | Unified cross-service logs and normalized evidence. |
| P0 | Deterministic root cause analysis and incident correlation. |
| P0 | Incident timeline and website failure correlation. |
| P1 | One-click diagnostic reports, optional AI assistant and read-only MCP integration. |
| P1 | Deployment impact analysis. |
| P2 | Optional 24/7 monitoring hub, subject to validated demand. |

Do not introduce AI, MCP, browser automation or a monitoring hub as part of cleanup. Preserve the offline, agentless, local-first core.

## 13. Ready-to-use Codex / Copilot instruction

```text
You are working on Tracelyn 2.0. Read this cleanup plan and the
existing Next Level Execution Roadmap before changing the codebase.

Current assignment: C0 and C1 ONLY (baseline and audit).

1. Inspect git status, current commit, manifests, frontend routing,
   Rust commands, SSH lifecycle, collectors, storage and tests.
2. Record baseline build/test commands and actual results. Use a
   disposable test environment; never connect to production unasked.
3. Inventory every KEEP, IMPROVE, MOVE, OPTIONAL, DEFER and DELETE
   CANDIDATE feature. Trace routes, IPC, jobs, events, DB tables,
   dependencies, permissions and existing user configuration.
4. Reconfirm previously reported CSP/keychain/repository concerns.
   Distinguish verified facts, reproduced bugs and hypotheses.
5. Create docs/audit/cleanup-inventory.md, cleanup-baseline.md,
   cleanup-security.md and cleanup-pr-plan.md with evidence,
   acceptance tests, migration/rollback risks and blockers.
6. Propose C2–C11 as small reviewable PRs; identify shared code and
   data that must be preserved. Flag uncertain feature decisions.
7. Do not rewrite the application, delete features, remove user data,
   rotate credentials, execute production commands, or introduce AI/MCP.
8. Stop after audit documentation and permitted test fixtures. Report
   findings and request owner approval before implementation.

For subsequent approved phases: implement only the assigned phase,
run relevant tests, report exact changed files and results, and do
not advance until the exit gate has been reviewed.
```

## 14. Source references and review limits

- Public repository: https://github.com/Darkhorse31/Tracelyn
- Sidebar: https://raw.githubusercontent.com/Darkhorse31/Tracelyn/main/src/components/layout/app-sidebar.tsx
- Infrastructure UI: https://raw.githubusercontent.com/Darkhorse31/Tracelyn/main/src/pages/infra/infra-page.tsx
- Rust startup / IPC: https://raw.githubusercontent.com/Darkhorse31/Tracelyn/main/src-tauri/src/lib.rs
- Tauri configuration: https://raw.githubusercontent.com/Darkhorse31/Tracelyn/main/src-tauri/tauri.conf.json

This document converts the previously discussed cleanup plan into an actionable Markdown specification. Public-source observations are inherited from the prior review, not freshly verified in this document creation step. Current local code, runtime behavior, performance, dependencies and security have not been audited here. Removal decisions, intervals and navigation are proposed product/engineering choices. No source code or existing roadmap has been modified.
