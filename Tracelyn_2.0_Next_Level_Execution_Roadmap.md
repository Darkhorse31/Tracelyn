# Tracelyn 2.0: Next Level

Phase-by-phase product, engineering and launch execution plan

25 November 2026 | Revision 2 | Companion to the master product and engineering specification

**Product promise:** Agentless, evidence-based production debugging. No mandatory agent, cloud account or AI key.

## Decisions to lock before development

| Decision | Direction |
| --- | --- |
| Target user | Full-stack developers, agencies and small SaaS teams with 1–20 Linux VPS servers. |
| Product boundary | Production troubleshooting; not hosting control panel, enterprise APM or general browser QA suite. |
| Keep | Rust, Tauri, React, TypeScript, SQLite; persistent SSH. |
| Flagship | Application discovery + unified evidence + root cause rules + incident timeline. |
| Remove from default | Kubernetes, queues, HAProxy, security administration; advanced APM opt-in. |
| AI website testing | Separate product; integrate through sanitized incident evidence later. |
| Release rule | No phase complete until acceptance tests and documented evidence pass. |

Use the Markdown companion with Codex or Copilot. This playbook supersedes the earlier roadmap ordering where safety, migration and release gates need to happen sooner; it does not authorize deleting code without an audit.

# 01 / Market and competitive position

Start with a narrow wedge rather than matching every monitoring platform.

| Market evidence | Implication |
| --- | --- |
| Grafana 2026 survey: complexity/overhead 38%; noise 34%; cost 31%; 1,363 respondents [S1]. | Reduce setup and investigation friction. This sample does not establish demand for Tracelyn. |
| Beszel: historical host metrics, Docker stats, alerts [S2]. | Do not compete on metric charts alone. |
| Termix: SSH, PM2, web server and Docker management [S3]. | Do not become a general admin toolbox. |
| ServerPlus and WatchSSH: SSH-based monitoring [S4–S5]. | Agentless is valuable but not unique. |
| Target hypothesis | Developers will use a local tool if it shortens 502, crash, DB and deployment diagnosis. |

## Primary workflow

```text
Add server -> verify identity -> connect -> discover apps
-> select failing app -> run checks -> inspect evidence
-> review likely cause -> copy report -> verify recovery
```

## Validation before expansion

Interview 20 developers; recruit 10–15 design partners; collect 20 anonymized real incident stories with permission. Compare manual SSH troubleshooting against Tracelyn using the same scenario. Do not interpret stars or download counts as evidence of repeat usage.

**Exit gate:** At least 5 design partners agree to test the first workflow; prioritize their top recurring failures. If fewer, revise positioning before expanding features.

# 02 / Current repository audit and scope

Public snapshot, not a runtime or complete security audit.

| Observed / advertised | Action |
| --- | --- |
| Root listing: no visible LICENSE; no description, site or topics [S6]. | Choose license with owner; update project metadata and release documentation. |
| Tauri config: CSP null; version 0.1.0 [S7]. | Threat-model and enforce tested restrictive policy; align release versions. |
| Cargo: Windows-native keyring; existing SSH manager, HostKeyStore and collectors [S8–S9]. | Verify host trust, secure credentials and platform behavior; reuse existing code. |
| Package scripts: dev/build/preview/tauri; React 19 [S10]. | Add lint, test, typecheck; align docs; verify existing Rust tests. |
| Sidebar and routes: many infrastructure/APM/admin destinations [S11–S12]. | Consolidate application-centric UI and preserve compatible links. |
| lib.rs registers diagnostics, logs, app discovery, incident/infra schedulers [S9]. | Inventory collectors, IPC, event subscribers and shared dependencies before disabling. |
| Runtime behavior, reliability, supported services | Unverified. Establish baseline by running app against disposable test servers. |

## Decision policy

Retain current working capabilities unless they are outside the target market or costly to maintain. For each removal record a feature ID, UI route, Rust command, collector, DB tables, shared dependencies, user impact, migration and rollback. Label findings verified, reproduced, suspected or proposed.

# 03 / Scope freeze: keep, move, remove

This is a proposed scope decision, not a claim that deferred features have no market.

| Keep / improve (P0) | Move / optional | Disable in default 2.0 |
| --- | --- | --- |
| SSH, host health, disk, process list | Detailed disk I/O, network, capacity | OS/security administration, Fail2Ban |
| PM2, Docker, systemd, Nginx, Apache | Caddy/Traefik after verified demand | Kubernetes and HAProxy |
| Basic PostgreSQL/MySQL/Redis; MongoDB if reliable | Slow queries, replication and deeper DB metrics | Kafka and RabbitMQ |
| App discovery, logs, error groups, incidents | OTel, traces, waterfalls, heatmaps | Unconfigured collectors and arbitrary writes |
| HTTP, DNS, TLS, alerts, audit | Terminal, cron, advanced metrics | File manager, hosting panel, cluster admin |
| Read-only diagnostics, exports | AI/MCP, deployment impact (P1) | Full browser testing and autonomous remediation |

## Deletion sequence

```text
Inventory -> classify -> dependency review -> feature gate
-> stop scheduler/IPC access -> migrate/redirect UI -> test
-> deprecate -> delete only when verified safe
```

Preserve user data. Do not drop SQLite tables just because navigation changes. Back up before migration, test upgrade on an existing profile, and retain rollback until release confidence is established.

**Exit gate:** Disabled integrations issue zero background probes. Legacy navigation is redirected or explained. Existing supported apps and historical data remain accessible.

# 04 / Proposed technical architecture

Preserve the current desktop stack and refactor incrementally around stable domain contracts.

```text
React/Tauri UI -> typed IPC -> Rust application services
  -> SSH connection manager -> bounded collectors
  -> normalized evidence -> SQLite + retention
  -> app graph -> rule engine -> incident lifecycle
  -> local report / optional AI / read-only MCP
```

| Domain | Required contract |
| --- | --- |
| Connection + collectors | Host-scoped sessions, bounded channels, typed results, cancellation, last successful sample. |
| App registry + dependencies | Stable app IDs; domain/port/process/relationship; confidence and user overrides. |
| Evidence + storage | Source IDs, event times, provenance, permissions, redaction and schema versions. |
| Diagnostics + incidents | Versioned rules, findings, evidence references, lifecycle, safe next steps. |
| IPC + integration | Typed inputs, scoped server/app authorization, paginated reads; no arbitrary shell access. |
| SQLite migration | Inspect existing schema first; add app dependency, evidence, findings, incidents and check tables only if not already present. |
| Security | OS keychain, host key store, restricted SSH account; no secret material in evidence or ordinary SQLite fields. |

## Proposed execution order

Phases 0–3: audit, security, scope and connection engine. Phases 4–8: discovery, logs, rules, incidents and website health. Phase 9: tested release. Phases 10–15: optional AI, MCP, deployment, hub, community and business development. Community work starts early in parallel.

**Exit gate:** Keep interfaces stable during migration; a disabled integration must not create jobs or expose unintended capabilities. No new service or database introduced without an architecture decision.

# Phase 00 — Full codebase audit

Create an evidence-backed implementation backlog. No speculative architecture rewrite.

**Depends on:** None | **Estimate:** 3–5 working days

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0001  Inventory | Map all frontend pages, routes, IPC commands, SSH command templates, collectors, jobs, event subscriptions, migrations and config. |
| TR-0002  Build baseline | Run npm ci, npm run build, Rust cargo check/test and existing Tauri development/build flow. Record exact environment and failures. |
| TR-0003  Scope registry | Classify each feature keep/improve/move/disable/delete candidate with dependency and data impact. |
| TR-0004  Security review | Trace host key acceptance, secrets storage, IPC boundaries, remote command arguments, update mechanism and privileged operations. |
| TR-0005  Runtime baseline | Connect to disposable Ubuntu/Debian VMs with PM2/Nginx, Docker and a restricted user. Measure discovery, refresh, logs and disconnect. |
| TR-0006  Bug backlog | Record defects, severity, evidence, reproduction, proposed fix and tests. |
| TR-0007  PR sequence | Document prerequisites, rollback plans and P0 gates in docs/audit/pr-plan.md. |

## Implementation locations

Existing src/, src-tauri/, package.json, Cargo.toml, tauri.conf.json, capabilities and docs/. Write docs/audit/*.md.

## Do not build in this phase

No new AI, MCP, UI rewrite, feature removal or production-server tests.

**Exit gate:** Audit artifacts reviewed; failures recorded rather than concealed; P0 risks and scope decisions approved. No functional changes or migrations in audit PR.

# Phase 01 — Security and build foundation

Fix security release blockers before expanding collection or AI.

**Depends on:** Phase 0 | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0101  Trust | Verify first-use host fingerprint confirmation; reject changed host key; test key rotation and cancellation. |
| TR-0102  Secrets | Use verified platform credential store; no plaintext fallback. Delete/update credentials safely. |
| TR-0103  IPC boundaries | Authorize server/app IDs, validate paths and typed args in Rust. Enforce read-only default; reject unsafe shell interpolation. |
| TR-0104  Tauri hardening | Replace null CSP with tested allowlist; minimize capabilities and external content access; preserve required WebView functionality. |
| TR-0105  Project hygiene | Add lint/typecheck/test scripts, format checks, locked dependency scanning, CI baseline and consistent versions. |
| TR-0106  Open-source foundation | Owner approves license after dependency review; create SECURITY.md, contribution guide and supported version policy. |

## Implementation locations

src-tauri/tauri.conf.json, capabilities, ssh/, secrets/, commands/, ops/, lib.rs, Cargo.toml, package.json, .github/workflows/ (proposed).

## Do not build in this phase

No general security administration, unrestricted remote shell from AI, or unsigned auto-update rollout.

**Exit gate:** Host key mismatch blocked; credentials never appear in config/logs; invalid IPC cannot mutate server; normal read-only workflows and CI pass.

# Phase 02 — Scope reduction and application UX

Reduce complexity without breaking existing supported workflows.

**Depends on:** Phases 0–1 | **Estimate:** 1 week

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0201  Navigation | Overview, Applications, Servers, Websites, Logs, Incidents, Alerts, Settings; Diagnostics inside app/incident. Advanced tools inside Integrations. |
| TR-0202  Route migration | Map old routes to new details or explicit retired states; preserve deep links where possible. |
| TR-0203  Integration registry | Create capability registry for active, optional, unsupported and unavailable integrations; backend enforces state. |
| TR-0204  Collector cleanup | Gate Kubernetes, queues, HAProxy and security admin probes by default; stop timers and subscriptions, not just UI. |
| TR-0205  Data preservation | Version migrations, backup old profile, preserve history and credentials references; remove code only after reference search. |
| TR-0206  Empty/error states | Distinguish no server, disconnected, permission denied, unsupported, stale and healthy. |

## Implementation locations

src/App.tsx, components/layout/app-sidebar.tsx, app-shell.tsx, pages/infra/infra-page.tsx, src-tauri/src/infra/, lib.rs and scheduler modules.

## Do not build in this phase

No visual redesign of every chart, no permanent deletion of unreviewed shared modules.

**Exit gate:** All old supported workflows pass smoke tests. Disabled features do not run remote commands or accept unsupported IPC. Upgrade retains data.

# Phase 03 — Persistent SSH and collection engine

One reliable authenticated transport per server with controlled channels.

**Depends on:** Phases 1–2 | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0301  Connection state | Model disconnected, connecting, connected, reconnecting, failed and trust/auth required. Provide last-success timestamps. |
| TR-0302  Session reuse | Keep transport alive independently of UI navigation; cap channels per host and bound output. |
| TR-0303  Recovery | Keepalive, exponential backoff/jitter, no endless retry for auth/host key failures; cancel cleanly. |
| TR-0304  Scheduling | Share per-server jobs, prevent overlapping polls, ref-count subscriptions, skip unsupported collectors. |
| TR-0305  Prioritization | Diagnostics higher priority than background metrics; bounded queues, per-command timeouts, backpressure. |
| TR-0306  Performance | Configure intervals: CPU/RAM 5s, app status 10s, process 15s, DB/HTTP 60s, discovery 120s; tune against baseline. |

## Implementation locations

connection/, ssh/, collectors/, events/, state/, metrics_ingest/, frontend servers-context and subscription hooks; confirm actual interfaces in audit.

## Do not build in this phase

Do not open a new SSH session per metric or run all collectors for every server.

**Exit gate:** Network drop/reconnect test; no duplicate jobs during route changes; stale data explicitly labeled; bounded tasks and queues under 5–20 host load.

# Phase 04 — Application discovery and dependency graph

Make applications, not infrastructure technologies, the product center.

**Depends on:** Phase 3 | **Estimate:** 2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0401  Discovery adapters | Reuse PM2, Docker, systemd, listening sockets and Nginx/Apache discovery. Add PHP-FPM where fixtures justify. |
| TR-0402  Stable identity | Persist app ID across process restarts; distinguish duplicate names, containers and domains; use host-scoped identities. |
| TR-0403  Dependency graph | Map domain -> reverse proxy -> upstream port -> process/container -> explicitly verified dependency. |
| TR-0404  Confidence | Label confirmed, inferred or manual edges and attach evidence; do not infer DB membership solely from same host. |
| TR-0405  Reconciliation | Merge, hide, rediscover, manual correction and removal; preserve user overrides across polling. |
| TR-0406  Detail UI | Overview, Diagnose, Logs, Requests, Errors, Dependencies, Incidents; optional Advanced. |

## Implementation locations

apps/, webserver/, infra/, commands/apps, src/pages/apps-page.tsx, src/pages/app-detail-page.tsx; proposed dependencies/ module.

## Do not build in this phase

No arbitrary scanning of env files or secret values; no Kubernetes topology.

**Exit gate:** Fixture maps PM2 + Nginx and Docker Compose apps correctly; stable IDs across restart; unknown dependencies marked unknown; manual edits survive rediscovery.

# Phase 05 — Unified logs and evidence storage

Turn scattered logs into a queryable, bounded and privacy-aware timeline.

**Depends on:** Phases 3–4 | **Estimate:** 2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0501  Adapters | PM2, Docker, journald, Nginx/Apache, custom files, permitted kernel events; database logs optional. |
| TR-0502  Event schema | UTC event/received time, host/app/source, severity, cursor, provenance, parser state, redaction state. |
| TR-0503  Streaming | Bound queues, pause/resume, cursor recovery, rotation/truncation, duplicate suppression, multiline traces. |
| TR-0504  Search | Filter by app, source, level and time; full-text where feasible; paginated/virtualized view. |
| TR-0505  Storage | Batch SQLite writes, retention quotas, indexes, deletion/export, clock-skew handling; no unlimited log replication. |
| TR-0506  Privacy | Redact before AI/export; preview external sharing; exclude sensitive fields by default. |

## Implementation locations

logs/, storage/, metrics_ingest/, commands/logs, src/pages/logs-page.tsx; proposed normalized evidence schema and migrations.

## Do not build in this phase

No cloud log shipping by default or collecting entire production log archives.

**Exit gate:** Rotation, reconnection, out-of-order timestamps and 10k-event fixture pass; no duplicate storm; configured disk quota enforced; export sanitized.

# Phase 06 — Deterministic root cause engine

Flagship: show a likely explanation backed by evidence, even without AI.

**Depends on:** Phases 4–5 | **Estimate:** 2–3 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0601  Engine | Versioned Rust rules with prerequisites, freshness, severity, evidence IDs, missing inputs and safe recommendations. |
| TR-0602  First 6 rules | 502 upstream unavailable; 504 timeout; app crash; restart loop; OOM termination; disk full. |
| TR-0603  Next 6 rules | DB unavailable; pool exhaustion; Redis unreachable; TLS expiry; DNS failure; port conflict. |
| TR-0604  Final 5 core rules | Docker unhealthy; failed systemd; permission error; CPU saturation; memory pressure. |
| TR-0605  Confidence | High/medium/low/unknown; distinguish symptom and causal claim; allow competing hypotheses and missing permission. |
| TR-0606  Rule tests | Positive/negative, stale/missing evidence, similar but unrelated events, time-window and recovery fixtures. |

## Implementation locations

Existing diagnostics/, intel/, insight/, commands/diagnostics; proposed rule registry, evidence correlator and report models.

## Do not build in this phase

No LLM-required rule execution; no automatic restart or system modification.

**Exit gate:** At least 15 validated scenario rules; all critical rules have false-positive and missing-data tests; no inferred cause represented as proven.

# Phase 07 — Incidents, alerts and diagnostic reports

Make findings usable for production debugging and handoff.

**Depends on:** Phases 5–6 | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0701  Incident identity | Fingerprint by app, symptom and dependency. Merge repeated findings, distinguish unrelated incidents. |
| TR-0702  Lifecycle | Open, acknowledged, resolved, reopened and unknown. Require recovery checks; avoid flapping on lost SSH. |
| TR-0703  Timeline | Correlate runtime, system, proxy and website events. Drill into original evidence. |
| TR-0704  Overview | Needs-attention first; active incidents, app health, stale servers, latest change and Investigate action. |
| TR-0705  Notifications | Desktop/webhook first; deduplication, cooldowns, delivery status and quiet hours. |
| TR-0706  Reports | Markdown/JSON/clipboard exports with rule versions, evidence, confidence, missing data and safe next steps. |

## Implementation locations

intel/, alerts/, diagnostics/, src/pages/intel/incident-page.tsx, overview-page.tsx, app-detail-page.tsx, report export service.

## Do not build in this phase

No full enterprise incident response suite, paging schedules or mandatory external service.

**Exit gate:** A simulated 502 becomes one incident; related evidence linked; lost connection does not resolve it; recovery closes it; report readable and sanitized.

# Phase 08 — Website health and external test boundary

Connect HTTP failures to infrastructure; keep browser QA a separate product.

**Depends on:** Phases 4–7 | **Estimate:** 1 week

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0801  Checks | HTTP status, redirects, timeouts, response latency, DNS and TLS expiry; safe GET/HEAD by default. |
| TR-0802  Vantage point | Record desktop/hub origin, resolver and timestamp; distinguish local connectivity from website outage. |
| TR-0803  App mapping | Link URL/domain to discovered app and proxy. Surface failed checks in incident timeline. |
| TR-0804  Security | Validate URL scheme and destination; limit redirect count, response size and time; avoid credential forwarding. |
| TR-0805  Integration contract | Document sanitized versioned browser-failure envelope: URL, timestamp, request ID, failed request, source and optional app mapping. |
| TR-0806  QA separation | Separate future Playwright app for devices, screenshots, console/network, accessibility and regression tests. |

## Implementation locations

Existing infra uptime/certificate commands; proposed websites/ domain and route; docs/integrations/website-evidence.md.

## Do not build in this phase

No Playwright bundling, screenshot diffing, full QA platform or claim of global availability.

**Exit gate:** Known DNS, TLS, 502, timeout and healthy fixtures classified correctly; related application diagnosis available; no browser runtime required.

# Phase 09 — Testing, performance and 2.0 release

Deliver a trustworthy desktop application before AI or cloud expansion.

**Depends on:** Phases 0–8 | **Estimate:** 2–3 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-0901  Test matrix | Rust unit/integration, React components, IPC contracts, migration, restricted-user VM and packaged desktop smoke tests. |
| TR-0902  Reliability | Network drop, host key mismatch, lost permissions, unavailable keyring, app crash, log rotation and long-running soak. |
| TR-0903  Cross-platform | Windows first; Linux and macOS only after native credential storage, packaging and platform tests pass. |
| TR-0904  Distribution | Version sync, release notes, signed installers where supported, checksums, SBOM and reproducible build instructions. |
| TR-0905  Onboarding | Demo fixture without production access; clear permission guide; first-connect wizard and privacy controls. |
| TR-0906  Release candidate | Invite design partners; fix P0/P1 defects; document supported combinations and known limitations. |

## Implementation locations

CI workflow, tests/fixtures (proposed), release docs, Tauri config, README, package/Cargo manifests.

## Do not build in this phase

No claim of macOS/Linux support solely because Tauri can build it.

**Exit gate:** No known critical security issues, no data loss in upgrade, successful diagnostic walkthrough and published tested platform matrix. Ship 2.0 only on passing platforms.

# Phase 10 — Optional AI debugging assistant

Explain deterministic findings with context, without surrendering production control.

**Depends on:** 2.0 core validated | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1001  Providers | Start one local and one BYOK provider; adapter interface for others after usage feedback. |
| TR-1002  Retrieval | Send relevant evidence only, with provenance, freshness and known missing data. Limit context size. |
| TR-1003  Privacy | Explicit provider consent, preview redacted payload, keychain storage and request cancellation. |
| TR-1004  Safety | Treat logs as untrusted data; no arbitrary commands, automatic repairs or permission escalation. |
| TR-1005  Output | Separate observed facts, hypotheses and suggested steps; reference evidence IDs; report uncertainty. |
| TR-1006  Evaluation | Compare AI summaries against deterministic fixtures and human review; track hallucinations and cost. |

## Implementation locations

Proposed ai/ adapters, settings, diagnostic report UI, redaction and prompt templates; reuse evidence API.

## Do not build in this phase

No provider lock-in, bundled costly models or mandatory AI subscription.

**Exit gate:** Offline core still works without AI; no secrets in test payloads; malicious log content cannot trigger tools; explanations grounded in evidence.

# Phase 11 — Read-only MCP for coding agents

Let coding agents inspect authorized production evidence and connect it to source code.

**Depends on:** Phases 7, 9–10 (AI optional) | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1101  Tool contracts | list_servers, list_applications, get_application_health, query_logs, get_incident, diagnose_application, export_report. |
| TR-1102  Transport | Prefer local stdio with explicit desktop authorization; scope each session to allowed servers and apps. |
| TR-1103  Permissions | Validate every tool call; bounded queries, read-only default, redact returned evidence; no terminal tool. |
| TR-1104  Isolation | Treat logs as untrusted; disallow command execution or arbitrary file reads via tool arguments. |
| TR-1105  Agent guides | Codex, Claude Code and VS Code/Copilot setup examples; verify each supported integration. |
| TR-1106  Tests | Protocol conformance, malformed requests, permission denial, oversized result, cancellation and revoked access. |

## Implementation locations

Proposed mcp/ adapter plus shared read-only service layer and docs/integrations/mcp.md; do not expose raw Tauri commands.

## Do not build in this phase

No unrestricted remote agent or automatic production patch deployment.

**Exit gate:** Authorized agent retrieves sanitized incident evidence; unauthorized host or mutation denied; no unauthenticated network listener.

# Phase 12 — Deployment correlation

Show what changed around an incident without pretending timing proves causation.

**Depends on:** Phases 7 and 9 | **Estimate:** 1–2 weeks

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1201  Events | Manual deployment marker first; GitHub/CI events through authenticated optional integration. |
| TR-1202  Identity | Link event to app, revision, environment, source and timestamp; deduplicate repeated deliveries. |
| TR-1203  Comparison | Before/after window for latency, errors, restarts and resource changes; show sample count. |
| TR-1204  Evidence | Correlate event and incident within configured window; label temporal association, not guaranteed cause. |
| TR-1205  UI | Deployment timeline and incident annotation; export revision and relevant evidence. |
| TR-1206  Verification | Test delayed/duplicate/missing deployment events, rollback markers and clock skew. |

## Implementation locations

Proposed deployments/ module, app details, incident timeline, migrations and integration docs.

## Do not build in this phase

No complete CI/CD platform or automatic rollback.

**Exit gate:** Known test deployment links to correct app and shows before/after values; no false causal claim when evidence is absent.

# Phase 13 — Optional continuous monitoring hub

Solve desktop-offline monitoring only after users demonstrate the need.

**Depends on:** Stable desktop + validated demand | **Estimate:** 4–8 weeks (conditional)

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1301  Discovery | Interview users about overnight outages, retention and team sharing; test willingness to host/pay. |
| TR-1302  Architecture | Self-hosted collector reuses SSH/evidence engine; desktop remains independent. Separate service process and explicit trust boundaries. |
| TR-1303  Security | Tenant isolation, encrypted transport, credential ownership, scoped keys, authentication and audit. |
| TR-1304  Operations | Bound storage, configurable retention, backups, health checks, queue backpressure and upgrades. |
| TR-1305  Notifications | Continuous alerts and delivery tracking; distinguish hub/desktop vantage point and last collection. |
| TR-1306  Pilot | Small opt-in cohort; measure uptime, cost per host, incident usefulness and support burden. |

## Implementation locations

New hub package/service only after architecture decision record; reuse core Rust logic where practical.

## Do not build in this phase

No mandatory cloud login, enterprise SaaS rewrite or multi-tenant launch before security review.

**Exit gate:** At least 5 pilot teams explicitly need continuous monitoring; cost model and threat model reviewed; hub can fail without breaking desktop.

# Phase 14 — Open-source distribution and community

Convert the working product into a project people can discover, trust and contribute to.

**Depends on:** Begin during Phase 0; launch after Phase 9 | **Estimate:** Ongoing

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1401  GitHub | Approved license, clear tagline, README screenshots/GIF, install instructions, supported platforms, issue templates, roadmap. |
| TR-1402  Website | Simple landing page: 502 demo, zero-agent setup, feature boundaries, download, docs and security statement. |
| TR-1403  Demo | Record a genuine lab failure -> evidence -> probable cause -> recovery; show permissions and offline use. |
| TR-1404  Launch | Share with self-hosting/developer communities under their rules; collect feedback, not empty promotion. |
| TR-1405  Contributions | Good first issues, test fixtures, architecture docs, review policy, changelog and contributor acknowledgments. |
| TR-1406  Feedback | Opt-in interviews and minimal privacy-preserving usage metrics; publish known limitations and fix cadence. |

## Implementation locations

README.md, LICENSE, SECURITY.md, CONTRIBUTING.md, GitHub issues/releases, product website (proposed).

## Do not build in this phase

No fake stars, fabricated benchmarks or claiming full production readiness before tests.

**Exit gate:** New user can install and diagnose demo from docs; security contact works; issues triaged; at least 20 genuine beta users recruited.

# Phase 15 — Monetization and ecosystem validation

Keep open-source core useful; sell operational convenience only if customers need it.

**Depends on:** Repeat usage + interviews | **Estimate:** Demand-gated

| Ticket / work item | Implementation requirement |
| --- | --- |
| TR-1501  Community | Free local diagnostics, SSH, logs, rules, incidents, exports and offline core. |
| TR-1502  Paid hypotheses | Optional hosted hub, team collaboration, longer managed retention, managed AI, support or deployment help. |
| TR-1503  Pricing interviews | Test willingness to pay and compare alternatives; proposed price experiments only, not validated pricing. |
| TR-1504  Unit economics | Measure storage, compute, alert costs, support time, churn and gross margin before scaling. |
| TR-1505  Website testing ecosystem | Build separate QA tool around Playwright; connect only through explicit sanitized evidence contract. |
| TR-1506  Decision | Proceed with paid pilot only if users repeatedly use core and identify a specific paid benefit. |

## Implementation locations

Business model and architecture decision records; no payment code until validation.

## Do not build in this phase

No paywall for essential community diagnostics or coupling independent products prematurely.

**Exit gate:** 5 interested paid-pilot users or equivalent concrete commitments; cost and support estimates documented. Otherwise focus on core adoption.

# 05 / Benchmark and release scorecard

Targets are proposed engineering gates, not measured current results. Record hardware, OS, versions, workload and raw samples.

| Scenario | Proposed target / test |
| --- | --- |
| First SSH connection | p95 < 10s on healthy lab network; measure separately from authentication prompts. |
| First discovery | p95 < 30s on representative supported VM; record service count. |
| Poll efficiency | One reused transport per host; no duplicate poll when page switches. |
| 5 / 20 servers | 30–60 min soak; bounded queue/memory; report SSH commands/min and remote CPU impact. |
| Logs | 10k synthetic events; no UI freeze; rotation/reconnect test; retention enforced. |
| Diagnostic correctness | 15+ scenario fixtures; report precision/recall by rule and false positives; no invented root causes. |
| Migration | Upgrade existing profile; verify config, incidents, historical metrics and keychain refs. |
| Security | No known unresolved critical credential/IPC/trust issues; all security fixtures pass. |
| Usability | New beta user completes connect-to-diagnosis demo without developer intervention. |

## Release milestones

| Milestone | Scope / release condition |
| --- | --- |
| 2.0 alpha | Phases 0–5; internal lab only. |
| 2.0 beta | Phases 6–8; limited real users; verified backup/rollback. |
| 2.0 stable | Phase 9 gates; tested platforms only. |
| 2.1 | Optional AI/MCP and deployment integration after validated core. |
| 2.x | Hub, wider integrations and commercial pilot only on demand. |

# 06 / Sprint 1: exact ticket backlog

Audit first. Do not begin the new diagnostic engine until the actual code and existing tests have been assessed.

| Ticket | Deliverable / definition of done |
| --- | --- |
| TR-0001 / Inventory | docs/audit/architecture.md; routes, IPC, collectors, data flow; source references. |
| TR-0002 / Baseline build | docs/audit/build-baseline.md; commands, environment, exit codes, failing tests. |
| TR-0003 / Feature matrix | docs/audit/feature-matrix.md; all features categorized with removal dependencies. |
| TR-0004 / Threat model | docs/audit/security.md; host keys, credential flow, IPC, remote actions, risks. |
| TR-0005 / Runtime test | docs/audit/runtime-baseline.md; disposable VM scenarios and measurements. |
| TR-0006 / Bug backlog | docs/audit/issues.md; severity, file, repro, actual/expected, evidence, proposed fix and test. |
| TR-0007 / Delivery plan | docs/audit/pr-plan.md; sequence, prerequisites, rollback and release gates. |

## First PR sequence after audit

PR-01: baseline tests and CI. PR-02: trust/credential/IPC security fixes (split by concern). PR-03: feature registry and backend gating. PR-04: navigation migration. PR-05: connection lifecycle. PR-06 onward: discovery, logs, rules and incidents in vertical slices. Adjust order for critical findings.

## Definition of done for each PR

Small reviewable change; linked ticket; existing tests pass or failures documented; new regression test; no secrets; migration and rollback where needed; screenshot for UX; notes for changed behavior; no unrelated refactoring.

# 07 / Coding-agent prompt: Phase 0

Paste this into Codex, Copilot or another coding agent inside the Tracelyn workspace. The full Markdown document provides phase context.

```text
Act as a senior Rust/Tauri/React production engineer auditing Tracelyn 2.0.
Read this execution roadmap and the existing repository before editing.
For Phase 0 only: do not modify application behavior or delete modules.

1. Map all frontend routes, IPC commands, Rust modules, SSH command
   templates, connection lifecycle, collectors, scheduler jobs, event
   subscriptions, SQLite migrations, credentials and remote operations.
2. Run the repository's available build, lint and test commands. Use a
   disposable Linux fixture, never production credentials or servers.
   Record exact commands, versions, exit codes and limitations.
3. Audit host key trust, credential flow, CSP/capabilities, permissions,
   command injection risk, storage retention and sensitive log exports.
4. Classify each feature: KEEP, IMPROVE, MOVE, DISABLE, DELETE CANDIDATE.
   For every removal, show dependencies, IPC/job impact and migration.
5. Create docs/audit/{architecture,build-baseline,feature-matrix,
   security,runtime-baseline,issues,pr-plan}.md.
6. Every issue must include ID, severity, module, file/line, evidence,
   reproduction, expected/actual, root cause (or unknown), fix proposal,
   acceptance test, dependency, and rollback risk.
7. Mark VERIFIED, REPRODUCED, SUSPECTED or PROPOSED. Never claim a test
   passed if it was not run. Do not fabricate a benchmark or vulnerability.
8. End with a prioritized Phase 1 backlog, PR ordering, blockers and
   a review checklist. Stop after the audit; await owner approval.
```

**Exit gate:** Only audit documentation and permitted test fixtures are produced. No product behavior changed. Owner can reproduce findings and approve the first implementation PR.

# 08 / Validation, risks and references

Use these checkpoints to decide whether to invest further, rather than treating roadmap completion as product-market fit.

| Risk / assumption | Mitigation / validation |
| --- | --- |
| Users only want basic metrics | Interview target users, compare diagnosis time with manual SSH; narrow workflow. |
| Agentless visibility incomplete | Show unsupported/permission denied/stale; use evidence confidence and optional integrations. |
| Desktop not always running | Explicit offline state; hub only when demand verified. |
| Security trust and access | Least privilege; documented permissions; real server access is opt-in; release blockers enforced. |
| Scope creep / support costs | Freeze P0; maintain optional registry; reject unrelated feature requests until evidence. |
| Adoption targets (proposed) | 50 beta users, 30 connected real servers, 25 incidents investigated, 15 weekly returning users, 5 paid-pilot prospects. |

## Sources and review limits

S1 https://grafana.com/observability-survey/2026/

S2 https://github.com/henrygd/beszel

S3 https://github.com/termix-ssh/termix

S4 https://github.com/motarekdevops/ServerPlus

S5 https://github.com/SimonWaldherr/WatchSSH

S6 https://github.com/Darkhorse31/Tracelyn

S7–S12 Tracelyn main: src-tauri/tauri.conf.json; src-tauri/Cargo.toml; src-tauri/src/lib.rs; package.json; src/components/layout/app-sidebar.tsx; src/App.tsx.

Public source reviewed 25 November 2026. The full local repository, packaged app, production performance and user interviews have not been verified. Estimates and gates are recommendations. No source code has been modified. Product owner must approve license, feature removals and paid model.
