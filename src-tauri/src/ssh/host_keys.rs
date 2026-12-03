use crate::config::write_atomic;
use russh::keys::{HashAlg, PublicKey};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostKeyChallenge {
    pub host: String,
    pub port: u16,
    pub fingerprint: String,
    pub previous_fingerprint: Option<String>,
}

impl fmt::Display for HostKeyChallenge {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.previous_fingerprint {
            Some(previous) => write!(
                formatter,
                "SSH host key changed for {}:{} (saved {}, received {})",
                self.host, self.port, previous, self.fingerprint
            ),
            None => write!(
                formatter,
                "Verify the SSH host key for {}:{} before connecting",
                self.host, self.port
            ),
        }
    }
}

#[derive(Debug, Error)]
pub enum HostKeyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    VerificationRequired(HostKeyChallenge),
    #[error("The SSH key changed during review. Retry the connection to see the current fingerprint.")]
    ReviewChanged,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct KnownHostsFile {
    entries: HashMap<String, String>,
}

pub struct HostKeyStore {
    path: PathBuf,
    data: KnownHostsFile,
}

impl HostKeyStore {
    pub fn load() -> Result<Self, HostKeyError> {
        Self::load_from(known_hosts_path())
    }

    pub(crate) fn load_from(path: PathBuf) -> Result<Self, HostKeyError> {
        let data = if path.exists() {
            let raw = fs::read_to_string(&path)?;
            serde_json::from_str(&raw)?
        } else {
            KnownHostsFile::default()
        };
        Ok(Self { path, data })
    }

    fn save(&self, data: &KnownHostsFile) -> Result<(), HostKeyError> {
        write_atomic(&self.path, &serde_json::to_vec_pretty(data)?)?;
        Ok(())
    }

    fn saved_fingerprint(&self, host: &str, port: u16) -> Option<&str> {
        self.data
            .entries
            .get(&host_key_id(host, port))
            .map(|stored| stored.trim_end_matches('='))
    }

    pub fn verify(&self, host: &str, port: u16, key: &PublicKey) -> Result<(), HostKeyError> {
        let fingerprint = fingerprint(key);
        let previous = self.saved_fingerprint(host, port);
        if previous == Some(fingerprint.as_str()) {
            Ok(())
        } else {
            Err(HostKeyError::VerificationRequired(HostKeyChallenge {
                host: host.to_string(),
                port,
                fingerprint,
                previous_fingerprint: previous.map(str::to_owned),
            }))
        }
    }

    pub fn verify_reviewed_key(
        &self,
        review: &HostKeyChallenge,
        key: &PublicKey,
    ) -> Result<(), HostKeyError> {
        self.check_review(review)?;
        if fingerprint(key) == review.fingerprint {
            Ok(())
        } else {
            Err(HostKeyError::ReviewChanged)
        }
    }

    fn check_review(&self, review: &HostKeyChallenge) -> Result<(), HostKeyError> {
        if self.saved_fingerprint(&review.host, review.port) == review.previous_fingerprint.as_deref()
        {
            Ok(())
        } else {
            Err(HostKeyError::ReviewChanged)
        }
    }

    pub fn save_reviewed_key(&mut self, review: &HostKeyChallenge) -> Result<(), HostKeyError> {
        self.check_review(review)?;
        let mut updated = self.data.clone();
        updated.entries.insert(
            host_key_id(&review.host, review.port),
            review.fingerprint.clone(),
        );
        self.save(&updated)?;
        self.data = updated;
        Ok(())
    }
}

fn host_key_id(host: &str, port: u16) -> String {
    format!("{}:{}", host, port)
}

fn fingerprint(key: &PublicKey) -> String {
    key.fingerprint(HashAlg::Sha256).to_string()
}

fn known_hosts_path() -> PathBuf {
    let base = dirs::data_local_dir().expect("local data dir");
    base.join("Tracelyn").join("known_hosts.json")
}

#[cfg(test)]
mod tests {
    use super::*;
    use russh::keys::{Algorithm, PrivateKey};

    fn fixture_public_key() -> PublicKey {
        PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)
            .unwrap()
            .public_key()
            .clone()
    }

    #[test]
    fn legacy_padded_fingerprints_remain_valid_for_the_saved_endpoint() {
        let key = PublicKey::from_openssh(
            "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea",
        ).unwrap();
        let store = HostKeyStore {
            path: PathBuf::new(),
            data: KnownHostsFile {
                entries: HashMap::from([(
                    "fixture:22".into(),
                    "SHA256:bbXpuKG6zhzdmnxq256TlqzFBzRl2f6OOg722cYNbU8=".into(),
                )]),
            },
        };
        assert!(store.verify("fixture", 22, &key).is_ok());
        assert!(matches!(
            store.verify("fixture", 2222, &key),
            Err(HostKeyError::VerificationRequired(HostKeyChallenge {
                previous_fingerprint: None,
                ..
            }))
        ));
    }

    #[test]
    fn failed_replacement_leaves_the_previous_pin_in_use() {
        let path = std::env::temp_dir().join(format!("tracelyn-host-key-{}", uuid::Uuid::new_v4()));
        // A directory at the destination prevents the temporary file from replacing it.
        fs::create_dir(&path).unwrap();
        let old_key = fixture_public_key();
        let new_key = fixture_public_key();
        let mut store = HostKeyStore {
            path: path.clone(),
            data: KnownHostsFile {
                entries: HashMap::from([("fixture:22".into(), fingerprint(&old_key))]),
            },
        };
        let Err(HostKeyError::VerificationRequired(review)) = store.verify("fixture", 22, &new_key)
        else {
            panic!("new host key must require approval");
        };

        let result = store.save_reviewed_key(&review);
        fs::remove_dir(&path).unwrap();
        assert!(matches!(result, Err(HostKeyError::Io(_))));
        assert!(store.verify("fixture", 22, &old_key).is_ok());
        assert!(matches!(
            store.verify("fixture", 22, &new_key),
            Err(HostKeyError::VerificationRequired(_))
        ));
    }
}
