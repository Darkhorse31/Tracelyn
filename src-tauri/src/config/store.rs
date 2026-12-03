use crate::webserver::RouteRule;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("server not found: {0}")]
    NotFound(String),
    #[error("Infrastructure cleanup for this server is pending. Restart Tracelyn and try again.")]
    RemovalPending,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AuthType {
    Key,
    Password,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerRecord {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: AuthType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_path: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub servers: Vec<ServerRecord>,
    /// Manual APM route-normalization rules keyed by server id.
    #[serde(default)]
    pub route_rules: HashMap<String, Vec<RouteRule>>,
    /// Optional Redis endpoint override (port, socket, or docker container).
    #[serde(default)]
    pub redis_targets: HashMap<String, RedisTargetConfig>,
    #[serde(default, skip_serializing_if = "HashSet::is_empty")]
    pending_infra_removals: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RedisTargetConfig {
    pub port: Option<u16>,
    pub socket: Option<String>,
    pub docker_container: Option<String>,
    pub label: Option<String>,
}

#[derive(Clone)]
pub struct ConfigStore {
    path: PathBuf,
    config: AppConfig,
}

impl ConfigStore {
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(config_path())
    }

    pub(crate) fn load_from(path: PathBuf) -> Result<Self, ConfigError> {
        let config = match fs::read(&path) {
            Ok(raw) => serde_json::from_slice(&raw)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => AppConfig::default(),
            Err(error) => return Err(error.into()),
        };
        Ok(Self { path, config })
    }

    pub fn save(&self) -> Result<(), ConfigError> {
        write_atomic(&self.path, &serde_json::to_vec_pretty(&self.config)?)?;
        Ok(())
    }

    pub fn list_servers(&self) -> &[ServerRecord] {
        &self.config.servers
    }

    pub fn get_server(&self, id: &str) -> Result<&ServerRecord, ConfigError> {
        self.config
            .servers
            .iter()
            .find(|s| s.id == id)
            .ok_or_else(|| ConfigError::NotFound(id.to_string()))
    }

    pub fn upsert_server(&mut self, record: ServerRecord) -> Result<ServerRecord, ConfigError> {
        if self.config.pending_infra_removals.contains(&record.id) {
            return Err(ConfigError::RemovalPending);
        }
        if let Some(existing) = self.config.servers.iter_mut().find(|s| s.id == record.id) {
            *existing = record.clone();
        } else {
            self.config.servers.push(record.clone());
        }
        Ok(record)
    }

    pub fn delete_server(&mut self, id: &str) -> Result<(), ConfigError> {
        let pos = self
            .config
            .servers
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| ConfigError::NotFound(id.to_string()))?;
        self.config.route_rules.remove(id);
        self.config.redis_targets.remove(id);
        self.config.servers.remove(pos);
        self.config.pending_infra_removals.insert(id.to_owned());
        Ok(())
    }

    pub(crate) fn pending_infra_removals(&self) -> &HashSet<String> {
        &self.config.pending_infra_removals
    }

    pub(crate) fn finish_infra_removals(&mut self) -> Result<(), ConfigError> {
        let mut staged = self.clone();
        staged.config.pending_infra_removals.clear();
        staged.save()?;
        *self = staged;
        Ok(())
    }

    pub fn route_rules(&self, server_id: &str) -> Vec<RouteRule> {
        self.config
            .route_rules
            .get(server_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_route_rules(
        &mut self,
        server_id: &str,
        rules: Vec<RouteRule>,
    ) -> Result<(), ConfigError> {
        self.get_server(server_id)?;
        if rules.is_empty() {
            self.config.route_rules.remove(server_id);
        } else {
            self.config.route_rules.insert(server_id.to_string(), rules);
        }
        Ok(())
    }

    pub fn redis_target(&self, server_id: &str) -> RedisTargetConfig {
        self.config
            .redis_targets
            .get(server_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn set_redis_target(
        &mut self,
        server_id: &str,
        target: RedisTargetConfig,
    ) -> Result<(), ConfigError> {
        self.get_server(server_id)?;
        let empty = target.port.is_none()
            && target.socket.as_ref().map(|s| s.is_empty()).unwrap_or(true)
            && target
                .docker_container
                .as_ref()
                .map(|s| s.is_empty())
                .unwrap_or(true)
            && target.label.as_ref().map(|s| s.is_empty()).unwrap_or(true);
        if empty {
            self.config.redis_targets.remove(server_id);
        } else {
            self.config
                .redis_targets
                .insert(server_id.to_string(), target);
        }
        Ok(())
    }
}

pub(crate) fn write_atomic(path: &Path, contents: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = file.write_all(contents).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

fn config_path() -> PathBuf {
    let base = dirs::data_local_dir().expect("local data dir");
    base.join("Tracelyn").join("config.json")
}
