use crate::apps::types::{LogSourceKind, LogSourceRef, TracelynApp};
use crate::events::SourceStatus;
use crate::logs::LogRingBuffer;
use crate::ssh::{quote_arg, start_command_follow, validate_remote_path, SshSession};
use std::collections::HashMap;
use tokio::sync::mpsc::error::TryRecvError;
use tokio::sync::mpsc::Receiver;

const MAX_TAILS: usize = 8;
const DRAIN_PER_SOURCE: usize = 400;

struct TailSlot {
    key: String,
    app_id: String,
    source_id: String,
    rx: Receiver<Result<String, String>>,
}

pub struct TailHub {
    slots: Vec<TailSlot>,
    generation: u64,
    statuses: HashMap<String, SourceStatus>,
}

impl TailHub {
    pub fn new() -> Self {
        Self {
            slots: Vec::new(),
            generation: 0,
            statuses: HashMap::new(),
        }
    }

    pub fn statuses(&self) -> &HashMap<String, SourceStatus> {
        &self.statuses
    }

    pub fn mark_stale(&mut self) {
        self.generation = self.generation.wrapping_sub(1);
    }

    pub async fn sync(
        &mut self,
        session: &SshSession,
        apps: &[TracelynApp],
        app_ids: Option<&[String]>,
        source_kinds: Option<&[String]>,
        generation: u64,
    ) {
        if generation == self.generation && !self.slots.is_empty() {
            return;
        }
        self.generation = generation;
        let desired = desired_sources(apps, app_ids, source_kinds);
        let desired_keys: Vec<String> = desired.iter().map(|(k, _, _)| k.clone()).collect();
        self.slots.retain(|slot| desired_keys.iter().any(|k| k == &slot.key));

        for (key, app_id, source) in desired {
            if self.slots.iter().any(|s| s.key == key) {
                continue;
            }
            let cmd = match follow_command(&source) {
                Ok(command) => command,
                Err(reason) => {
                    self.statuses.insert(source.id, SourceStatus {
                        ok: false,
                        reason: Some(reason),
                        fix_hint: None,
                    });
                    continue;
                }
            };
            match start_command_follow(session, &cmd).await {
                Ok(rx) => {
                    self.statuses.insert(
                        source.id.clone(),
                        SourceStatus {
                            ok: true,
                            reason: None,
                            fix_hint: None,
                        },
                    );
                    self.slots.push(TailSlot {
                        key,
                        app_id,
                        source_id: source.id,
                        rx,
                    });
                }
                Err(err) => {
                    self.statuses.insert(
                        source.id.clone(),
                        status_from_message(&err.to_string()),
                    );
                }
            }
        }
    }

    pub fn drain(&mut self, buf: &mut LogRingBuffer) {
        for slot in &mut self.slots {
            for _ in 0..DRAIN_PER_SOURCE {
                match slot.rx.try_recv() {
                    Ok(Ok(line)) => {
                        buf.push(&slot.source_id, Some(&slot.app_id), &line);
                        self.statuses.insert(
                            slot.source_id.clone(),
                            SourceStatus {
                                ok: true,
                                reason: None,
                                fix_hint: None,
                            },
                        );
                    }
                    Ok(Err(msg)) => {
                        self.statuses
                            .insert(slot.source_id.clone(), status_from_message(&msg));
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.statuses.insert(
                            slot.source_id.clone(),
                            SourceStatus {
                                ok: false,
                                reason: Some("log follow stopped".into()),
                                fix_hint: Some(
                                    "Rediscover applications. The SSH channel for this log closed."
                                        .into(),
                                ),
                            },
                        );
                        break;
                    }
                }
            }
        }
    }
}

fn desired_sources(
    apps: &[TracelynApp],
    app_ids: Option<&[String]>,
    source_kinds: Option<&[String]>,
) -> Vec<(String, String, LogSourceRef)> {
    let mut out = Vec::new();
    for app in apps {
        if app.hidden {
            continue;
        }
        if let Some(ids) = app_ids {
            if !ids.is_empty() && !ids.iter().any(|id| id == &app.id) {
                continue;
            }
        }
        for source in &app.log_sources {
            if matches!(
                source.kind,
                LogSourceKind::NginxAccess | LogSourceKind::ApacheAccess
            ) {
                // ponytail: access logs already followed by WebPipeline
                continue;
            }
            let kind_name = kind_name(source.kind);
            if let Some(kinds) = source_kinds {
                if !kinds.is_empty()
                    && !kinds
                        .iter()
                        .any(|k| k.eq_ignore_ascii_case(kind_name) || k == &source.id)
                {
                    continue;
                }
            }
            let key = format!(
                "{}:{}:{}",
                app.id,
                source.id,
                source.path.clone().unwrap_or_else(|| source.container_id.clone().unwrap_or_default())
            );
            out.push((key, app.id.clone(), source.clone()));
        }
    }
    out.sort_by_key(|(_, _, src)| source_rank(src.kind));
    out.truncate(MAX_TAILS);
    out
}

fn kind_name(kind: LogSourceKind) -> &'static str {
    match kind {
        LogSourceKind::Stdout => "stdout",
        LogSourceKind::Stderr => "stderr",
        LogSourceKind::Journald => "journald",
        LogSourceKind::Docker => "docker",
        LogSourceKind::NginxAccess => "nginx_access",
        LogSourceKind::NginxError => "nginx_error",
        LogSourceKind::ApacheAccess => "apache_access",
        LogSourceKind::Custom => "custom",
    }
}

fn source_rank(kind: LogSourceKind) -> u8 {
    match kind {
        LogSourceKind::Stderr => 0,
        LogSourceKind::Stdout => 1,
        LogSourceKind::NginxError => 2,
        LogSourceKind::Docker => 3,
        LogSourceKind::Journald => 4,
        LogSourceKind::Custom => 5,
        LogSourceKind::NginxAccess | LogSourceKind::ApacheAccess => 9,
    }
}

pub(crate) fn validate_source(source: &LogSourceRef) -> Result<(), String> {
    match source.kind {
        LogSourceKind::Journald => {
            let unit = source.path.as_deref().unwrap_or_default();
            if unit.is_empty() || unit.len() > 256 || unit.chars().any(char::is_control) {
                return Err("Invalid journal unit.".into());
            }
            Ok(())
        }
        LogSourceKind::Docker => {
            let id = source.container_id.as_deref().unwrap_or_default();
            crate::ssh::validate_container_id(id)
        }
        _ => validate_remote_path(source.path.as_deref().unwrap_or_default()),
    }
}

fn follow_command(source: &LogSourceRef) -> Result<String, String> {
    validate_source(source)?;
    let command = match source.kind {
        LogSourceKind::Journald => {
            let unit = quote_arg(source.path.as_deref().unwrap_or_default());
            format!("journalctl --unit={unit} -n 500 -f -o cat --no-pager 2>&1")
        }
        LogSourceKind::Docker => {
            let id = quote_arg(source.container_id.as_deref().unwrap_or_default());
            format!("docker logs -f --tail 500 --since 15m -- {id} 2>&1")
        }
        _ => {
            let path = source.path.as_deref().unwrap_or_default();
            if path.contains('*') || path.contains('?') {
                // Expand an already-parsed argument once, with word splitting disabled.
                let glob = r#"shopt -s nullglob
IFS=
files=( $1 )
if [ "${#files[@]}" -eq 0 ]; then printf 'No such file: %s\n' "$1"; exit 1; fi
exec tail -n 500 -F -- "${files[@]}""#;
                format!("bash -c {} tracelyn {} 2>&1", quote_arg(glob), quote_arg(path))
            } else {
                format!("tail -n 500 -F -- {} 2>&1", quote_arg(path))
            }
        }
    };
    Ok(command)
}

#[cfg(test)]
mod command_tests {
    use super::*;

    #[test]
    fn log_targets_are_typed_and_passed_as_data() {
        let mut source = LogSourceRef {
            id: "fixture".into(), kind: LogSourceKind::Custom,
            path: Some("/var/log/Pat's logs/*.log".into()), container_id: None,
            vhost: None, readable: true, issue: None, fix_hint: None,
        };
        let tail = follow_command(&source).unwrap();
        assert!(tail.ends_with(" tracelyn '/var/log/Pat'\\''s logs/*.log' 2>&1"));
        source.path = Some("relative.log".into());
        assert!(follow_command(&source).is_err());
        source.kind = LogSourceKind::Journald;
        source.path = Some("fixture.service".into());
        let journal = follow_command(&source).unwrap();
        assert!(journal.starts_with("journalctl --unit='fixture.service'"));
        assert!(!journal.contains("sudo"));
        source.kind = LogSourceKind::Docker;
        source.container_id = Some("fixture-container".into());
        assert!(follow_command(&source).unwrap().contains("-- 'fixture-container'"));
        source.container_id = Some("fixture container".into());
        assert!(follow_command(&source).is_err());
    }
}

pub fn status_from_message(msg: &str) -> SourceStatus {
    let lower = msg.to_lowercase();
    if lower.contains("permission denied") {
        SourceStatus {
            ok: false,
            reason: Some("permission denied".into()),
            fix_hint: Some(
                "Add the SSH user to the adm group (sudo usermod -aG adm USER) and reconnect."
                    .into(),
            ),
        }
    } else if lower.contains("no such file") || lower.contains("cannot open") {
        SourceStatus {
            ok: false,
            reason: Some("missing".into()),
            fix_hint: Some(
                "The log file is missing or was rotated away. Confirm the path, or wait for the process to recreate it."
                    .into(),
            ),
        }
    } else {
        SourceStatus {
            ok: false,
            reason: Some(msg.chars().take(180).collect()),
            fix_hint: Some("Check the path and that the SSH user can read it.".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::types::{AppKind, AppOrigin, AppStatus};

    fn app_with(kind: LogSourceKind, path: &str) -> TracelynApp {
        TracelynApp {
            id: "app-1".into(),
            server_id: "s".into(),
            name: "api".into(),
            kind: AppKind::Pm2,
            status: AppStatus::Online,
            origin: AppOrigin::Discovered,
            hidden: false,
            pids: vec![],
            ports: vec![],
            domains: vec![],
            tags: vec![],
            log_sources: vec![LogSourceRef {
                id: "src".into(),
                kind,
                path: Some(path.into()),
                container_id: None,
                vhost: None,
                readable: true,
                issue: None,
                fix_hint: None,
            }],
            cpu_percent: None,
            memory_bytes: None,
            restarts: None,
            uptime_secs: None,
            cwd: None,
            interpreter: None,
            linked_app_ids: vec![],
            metrics: None,
        }
    }

    #[test]
    fn skips_access_logs_and_caps() {
        let apps = vec![
            app_with(LogSourceKind::NginxAccess, "/var/log/nginx/a.log"),
            app_with(LogSourceKind::Stderr, "/var/log/app.err"),
        ];
        let desired = desired_sources(&apps, None, None);
        assert_eq!(desired.len(), 1);
        assert!(desired[0].2.path.as_deref().unwrap().contains("app.err"));
    }

    #[test]
    fn permission_hint() {
        let st = status_from_message("tail: cannot open '/var/log/x': Permission denied");
        assert!(!st.ok);
        assert_eq!(st.reason.as_deref(), Some("permission denied"));
        assert!(st.fix_hint.unwrap().contains("adm"));
    }
}
