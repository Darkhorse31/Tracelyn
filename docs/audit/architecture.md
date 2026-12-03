# Phase 00 architecture inventory

TR-0001 · Source baseline `e2dff10` · **Verified in source**. Runtime behavior is tracked in [TR-0005](runtime-baseline.md).

## Desktop data flow

React routes render inside `AppShell` and share `ServersProvider`. TypeScript API wrappers call Tauri IPC. Rust resolves local profiles and credentials, executes collectors over SSH or the desktop network, and publishes snapshots through `EventHub`. React hooks consume those snapshots and query stored history through IPC. Server profiles and known hosts are JSON files. Metrics, app overrides, alerts, incidents, and related history share a SQLite database. SSH credentials and integration secrets use the keyring. [Routes](../../src/App.tsx) · [IPC wrappers](../../src/lib/api.ts) · [Startup](../../src-tauri/src/lib.rs) · [App state](../../src-tauri/src/state/mod.rs)

## Frontend routes

| Routes | Current surface |
| --- | --- |
| `/`, `/server`, `/settings` | Fleet overview, selected server, profile and retention settings |
| `/apps`, `/apps/:appId`, `/logs` | App registry, application detail, searchable log explorer |
| `/web`, `/apm` | Access log traffic, route metrics and endpoint timing |
| `/traces`, `/traces/:traceId`, `/map`, `/errors`, `/slow-queries` | Trace list and detail, service map, error issues, database slow queries |
| `/redis` | Redis metrics, target and authentication |
| `/infra/databases`, `/infra/queues`, `/infra/balancers`, `/infra/containers` | Database, queue, proxy, Docker and Kubernetes views |
| `/infra/certificates`, `/infra/cron`, `/infra/capacity`, `/infra/security` | Certificate and uptime checks, cron/timers, capacity, security inventory |
| `/alerts`, `/intel`, `/intel/incidents/:incidentId` | Metric alerts, intelligence tabs and incident detail |
| `/ops`, `/ops/terminal` | Audit and SSH terminal |
| `/setup`, `/how-it-works`, unmatched path | Setup checks, help and redirect to overview |

[Router](../../src/App.tsx) · [Infrastructure sections](../../src/pages/infra/infra-page.tsx) · [Sidebar](../../src/components/layout/app-sidebar.tsx)

## Registered desktop commands

The Tauri handler contains 107 registrations after the SSH trust change. Prefix notation in braces expands to each individual command name. [Handler list](../../src-tauri/src/lib.rs)

| Rust owner | Registered commands |
| --- | --- |
| infra (9) | `get_infra_snapshot`, `refresh_infra`, `get_infra_target`, `set_infra_target`, `list_infra_domains`, `list_uptime_checks`, `upsert_uptime_check`, `delete_uptime_check`, `run_uptime_check` |
| commands (18) | `list_servers`, `list_server_statuses`, `upsert_server`, `delete_server`, `test_server_connection`, `approve_ssh_host_key`, `connect_server`, `disconnect_server`, `{subscribe,unsubscribe}_{overview_metrics,server_metrics,web_traffic,apm_metrics,redis_metrics}` |
| apps (8) | `list_apps`, `get_app`, `upsert_manual_app_cmd`, `hide_app`, `merge_apps`, `rediscover_apps`, `subscribe_apps`, `unsubscribe_apps` |
| logs (4) | `subscribe_log_stream`, `unsubscribe_log_stream`, `get_log_snapshot`, `set_log_paused` |
| diagnostics (1), setup (3) | `get_server_diagnostics`, `run_setup_checks`, `list_ssh_private_keys`, `inspect_ssh_private_key` |
| insight (9) | `list_traces`, `get_trace`, `get_service_map`, `list_error_issues`, `set_error_issue_state`, `list_slow_queries`, `get_insight_setup`, `set_otel_paths`, `set_slowlog_path` |
| webtraffic (4) | `get_route_rules`, `set_route_rules`, `get_web_traffic_snapshot`, `get_apm_snapshot` |
| redis (7) | `set_redis_password`, `set_redis_username`, `set_redis_target`, `get_redis_target`, `get_redis_snapshot`, `redis_auth_status`, `test_redis_connection` |
| storage_alerts (7) | `get_retention_config`, `set_retention_config`, `query_metric_series`, `list_alert_rules`, `upsert_alert_rule`, `delete_alert_rule`, `list_alert_history` |
| intel (25) | `intel_list_rules`, `intel_upsert_rule`, `intel_delete_rule`, `intel_evaluate`, `intel_list_channels`, `intel_upsert_channel`, `intel_delete_channel`, `intel_test_channel`, `intel_list_incidents`, `intel_get_incident`, `intel_ack_incident`, `intel_resolve_incident`, `intel_add_incident_note`, `intel_anomaly_series`, `intel_list_anomalies`, `intel_export_report`, `intel_export_config`, `intel_import_config`, `intel_list_views`, `intel_upsert_view`, `intel_delete_view`, `intel_list_digests`, `intel_upsert_digest`, `intel_delete_digest`, `intel_send_digest` |
| ops (12) | `ops_get_mode`, `ops_set_mode`, `ops_set_sudo_password`, `ops_sudo_configured`, `ops_preview`, `ops_run`, `ops_list_audit`, `ops_export_audit`, `ops_terminal_{open,write,resize,close}` |

## Transport, collectors and jobs

The monitor manages a task by server ID, authenticates through `russh` and polls on that transport. An unknown or changed host key stops the retry loop until the user reviews the fingerprint and reconnects. Operations and terminal use an operations session pool. Setup and connection tests also open sessions independently. Each new SSH session checks the same endpoint pin before authentication. [Monitor](../../src-tauri/src/connection/manager.rs) · [SSH session](../../src-tauri/src/ssh/session.rs) · [Operations sessions](../../src-tauri/src/ops/remote.rs) · [Setup IPC](../../src-tauri/src/commands/setup.rs)

| Owner and trigger | Work and representative remote templates |
| --- | --- |
| SSH connection and test | Read OS identity and hostname after authentication. Open exec channels for one-shot collectors and separate channels for streaming tails. [Session](../../src-tauri/src/ssh/session.rs) |
| System each 2s / 5s / 15s | Fast host metrics via `/proc` and `df`, processes and socket summary, service inventory via systemd. [Templates](../../src-tauri/src/collectors/system/mod.rs) |
| Discovery at connection, every 60s and on request | PM2 homes and process list, systemd units and unit files, Docker process list, Nginx config, listening sockets, Apache vhosts/config. Apply manual overrides and collapse duplicates. [Templates](../../src-tauri/src/apps/discover.rs) · [Reconciliation](../../src-tauri/src/apps/merge.rs) |
| Web initial setup and 1s publication | Detect Nginx/Apache with process, version and config reads. Follow readable access logs, normalize routes and derive traffic and APM metrics. [Detection](../../src-tauri/src/webserver/mod.rs) · [Pipeline](../../src-tauri/src/connection/web_pipeline.rs) |
| App logs alongside web | Select app sources and start file, journald or Docker followers. Preserve a bounded in-memory ring and periodically publish snapshots. [SSH templates](../../src-tauri/src/logs/follow.rs) · [Ring](../../src-tauri/src/logs/buffer.rs) |
| Redis every 10s after detection/target resolution | Probe endpoints, use tunneled RESP or CLI modes for Redis reads, sample metrics and feed alerts. Discovery refreshes endpoints. [Probe](../../src-tauri/src/connection/redis_probe.rs) · [Transport and commands](../../src-tauri/src/collectors/redis/link.rs) |
| Insight on connection, periodic detect and due poll | Discover or read configured OTLP/slow-query paths with bounded file-read scripts, parse traces/errors/slow logs and store evidence used by intelligence. [Detection](../../src-tauri/src/insight/detect.rs) · [Polling/templates](../../src-tauri/src/insight/poller.rs) |
| Infrastructure over monitor transport | Presence (30s). 30s workers for MySQL, PostgreSQL, MongoDB, RabbitMQ, HAProxy, Traefik, Caddy and Docker. 60s for Kafka, Nginx upstreams, K8s, SSH security, ports and Fail2Ban. 300s for cron, capacity and logins, 1800s for updates, 3600s for certificates. Each uses its matching template and parser plus a presence gate. Refresh generation wakes workers. [Workers](../../src-tauri/src/infra/remote.rs) · [Templates](../../src-tauri/src/infra/scripts.rs) · [Presence](../../src-tauri/src/infra/presence.rs) |
| Infrastructure local scheduler | Checks saved HTTP targets and TLS/DNS from the desktop. Resolves domains, launches `curl.exe` with separate arguments for HTTP and uses local TLS inspection. [Scheduler and local checks](../../src-tauri/src/infra/local.rs) |
| Setup on demand | Read identity, group membership, commands, service and path permissions. Return suggested setup actions to the UI. [Probe and suggestions](../../src-tauri/src/setup/mod.rs) |
| Operations on demand | Backend plan selects supported PM2, Docker, systemd and Nginx/Apache actions, optional sudo and health checks. Terminal opens an interactive PTY. [Plan templates](../../src-tauri/src/ops/plan.rs) · [Executor](../../src-tauri/src/ops/remote.rs) |
| Startup jobs | Event flush at 250 ms, storage maintenance at 300 s, intelligence scheduler with 2s wake loop and its maintenance cadence, infrastructure local scheduler. Host/web/Redis samples also trigger live alert and intelligence evaluation. [Startup](../../src-tauri/src/lib.rs) · [Events](../../src-tauri/src/events/hub.rs) · [Ingest](../../src-tauri/src/metrics_ingest.rs) · [Intelligence](../../src-tauri/src/intel/mod.rs) |

## Event producers and frontend subscribers

| Event | Consumer |
| --- | --- |
| `server-statuses` | [use-servers](../../src/hooks/use-servers.ts) and shared [servers context](../../src/contexts/servers-context.tsx) |
| `overview-metrics`, `server-metrics:<id>` | [Overview hook](../../src/hooks/use-overview-metrics.ts), [server metrics hook](../../src/hooks/use-server-metrics.ts) |
| `web-traffic:<id>`, `apm-metrics:<id>`, `redis-metrics:<id>` | [Web hook](../../src/hooks/use-web-traffic.ts), [APM hook](../../src/hooks/use-apm-endpoints.ts), [Redis hook](../../src/hooks/use-redis-dashboard.ts) |
| `apps-updated:<id>`, `log-stream:<id>` | [Apps hook](../../src/hooks/use-apps.ts), [log hook](../../src/hooks/use-log-stream.ts) |
| `alert-transition` | [Alerts hook](../../src/hooks/use-alerts.ts), [announcer](../../src/components/alerts/alert-announcer.tsx) |
| `ops-terminal:<tabId>` | [Terminal page](../../src/pages/ops/terminal-page.tsx) |
| `intel-notice` | Emitted with a native notification. No matching frontend subscription found in the audited source. [Producer](../../src-tauri/src/intel/mod.rs) |

Subscription IPC controls frontend delivery. Connection-owned jobs can continue when a view unmounts. [Event hub](../../src-tauri/src/events/hub.rs) · [Connection collectors](../../src-tauri/src/connection/manager.rs)

## Configuration and migration entry points

| Store | Data and initialization |
| --- | --- |
| Local `Tracelyn/config.json` | Profiles, local key paths, route rules and Redis target metadata. [Config store](../../src-tauri/src/config/store.rs) |
| Local `Tracelyn/known_hosts.json` | Host/port fingerprints. [Host keys](../../src-tauri/src/ssh/host_keys.rs) |
| OS keyring | SSH passwords/passphrases, Redis authentication, sudo, infrastructure credentials and notification secrets. [Shared keyring](../../src-tauri/src/secrets/mod.rs) · [Infra](../../src-tauri/src/infra/mod.rs) · [Channels](../../src-tauri/src/intel/notify.rs) |
| Local `Tracelyn/metrics.db` | Startup opens the database and initializes `app_settings`, `metric_raw`, `metric_rollup`, Insight and Ops. Alert bootstrap creates `alert_rules`, `alert_rule_state`, `alert_events`. [Storage](../../src-tauri/src/storage/schema.rs) · [Alert rules](../../src-tauri/src/alerts/rules.rs) · [Alert events](../../src-tauri/src/alerts/history.rs) |
| App overrides and infra | `app_registry`; `infra_settings`, `infra_domains`, `infra_checks`, `infra_check_results`, `infra_disk`. [App store](../../src-tauri/src/apps/store.rs) · [Infra store](../../src-tauri/src/infra/store.rs) |
| Insight and Ops | `insight_meta`, `otel_paths`, `slowlog_paths`, `spans`, `otel_logs`, `error_issues`, `slow_queries`, `audit_log`. [Insight store](../../src-tauri/src/insight/store.rs) · [Audit store](../../src-tauri/src/ops/audit.rs) |
| Incident intelligence | `intel_rules`, `intel_rule_state`, `intel_channels`, `intel_incidents`, `intel_timeline`, `intel_feed`, `intel_anomalies`, `intel_baseline`, `intel_log_hit`, `intel_restarts`, `intel_views`, `intel_digests`, `intel_seen_alert`. [Intel store](../../src-tauri/src/intel/store.rs) |

DDL is distributed across modules through idempotent initialization. No central SQLite `user_version` migration sequence was found. Logs from the general follower are held in memory. Metric and Insight maintenance prune rows, while infrastructure limits stored check history and retains disk samples under its own policies. [Storage jobs](../../src-tauri/src/storage/jobs.rs) · [Infra retention](../../src-tauri/src/infra/store.rs)

## Desktop configuration

The project uses Vite on localhost port 1420, Tauri’s single main window, and Windows-native keyring. TR-0104 defines separate production and development CSPs, grants the main WebView four native permissions, and keeps Windows notifications in Rust. npm, Cargo and Tauri report app version `0.1.0`. [Vite](../../vite.config.ts) · [Tauri config](../../src-tauri/tauri.conf.json) · [Capability](../../src-tauri/capabilities/default.json) · [Windows WebView checks](build-baseline.md#tr-0104-windows-webview-verification)

### Rust module ownership index

- Transport and infrastructure: `ssh`, `connection`, `collectors`, `infra`, `webserver`.
- Application evidence and evaluation: `apps`, `logs`, `diagnostics`, `insight`, `intel`, `alerts`, `metrics`, `metrics_ingest`.
- Local boundaries: `commands`, `config`, `events`, `ops`, `secrets`, `setup`, `state`, `storage`. `copy_guard` compiles only for tests. [Module declarations](../../src-tauri/src/lib.rs)
