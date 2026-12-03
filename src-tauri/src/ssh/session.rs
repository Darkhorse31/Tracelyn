use crate::config::{AuthType, ServerRecord};
use crate::secrets::{get_secret, SecretError, SecretKind};
use crate::ssh::host_keys::{HostKeyChallenge, HostKeyError, HostKeyStore};
use russh::client;
use russh::keys::{
    load_secret_key, Algorithm, HashAlg, PrivateKeyWithHashAlg, PublicKeyOrCertificate,
};
use russh::ChannelMsg;
use std::sync::Arc;
use std::time::Duration;
use thiserror::Error;
use tokio::sync::Mutex;

#[derive(Debug, Error)]
pub enum SshError {
    #[error("SSH: {0}")]
    Russh(#[from] russh::Error),
    #[error("keys: {0}")]
    Keys(#[from] russh::keys::Error),
    #[error("secret: {0}")]
    Secret(#[from] SecretError),
    #[error("host key: {0}")]
    HostKey(#[from] HostKeyError),
    #[error("authentication failed for {0}")]
    AuthFailed(String),
    #[error("command failed: {0}")]
    Command(String),
    #[error("{0}")]
    Message(String),
}

impl SshError {
    pub fn host_key_challenge(&self) -> Option<&HostKeyChallenge> {
        match self {
            Self::HostKey(HostKeyError::VerificationRequired(challenge)) => Some(challenge),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectionTestResult {
    pub success: bool,
    pub os_info: String,
    pub hostname: Option<String>,
}

pub struct SshHandler {
    host: String,
    port: u16,
    host_keys: Arc<Mutex<HostKeyStore>>,
    review: Option<HostKeyChallenge>,
}

pub type SshSession = client::Handle<SshHandler>;

impl client::Handler for SshHandler {
    type Error = SshError;

    async fn check_server_key(
        &mut self,
        server_public_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey { key, .. } = server_public_key else {
            return Ok(false);
        };
        let store = self.host_keys.lock().await;
        match &self.review {
            Some(review) => store.verify_reviewed_key(review, key)?,
            None => store.verify(&self.host, self.port, key)?,
        }
        Ok(true)
    }
}

pub async fn test_connection(
    server: &ServerRecord,
    password_override: Option<String>,
    key_passphrase_override: Option<String>,
    host_keys: Arc<Mutex<HostKeyStore>>,
) -> Result<ConnectionTestResult, SshError> {
    let session = connect(server, password_override, key_passphrase_override, host_keys).await?;
    let os_info = run_command(&session, "cat /etc/os-release 2>/dev/null || uname -a")
        .await?
        .trim()
        .to_string();
    let hostname = run_command(&session, "hostname -f 2>/dev/null || hostname")
        .await
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "", "English")
        .await;
    Ok(ConnectionTestResult {
        success: true,
        os_info,
        hostname,
    })
}

pub async fn connect_persistent(
    server: &ServerRecord,
    host_keys: Arc<Mutex<HostKeyStore>>,
) -> Result<SshSession, SshError> {
    connect(server, None, None, host_keys).await
}

async fn connect(
    server: &ServerRecord,
    password_override: Option<String>,
    key_passphrase_override: Option<String>,
    host_keys: Arc<Mutex<HostKeyStore>>,
) -> Result<SshSession, SshError> {
    let mut session = connect_transport(&server.host, server.port, host_keys, None).await?;

    let authed = match server.auth_type {
        AuthType::Password => {
            let password = match password_override {
                Some(p) => p,
                None => get_secret(&server.id, SecretKind::Password)?,
            };
            session
                .authenticate_password(&server.username, &password)
                .await?
        }
        AuthType::Key => {
            let key_path = server
                .key_path
                .as_ref()
                .ok_or_else(|| SshError::Message("SSH key path is required".into()))?;
            let passphrase = if let Some(p) = key_passphrase_override.filter(|p| !p.is_empty()) {
                Some(p)
            } else {
                match get_secret(&server.id, SecretKind::KeyPassphrase) {
                    Ok(p) => Some(p),
                    Err(SecretError::NotFound(_)) => None,
                    Err(e) => return Err(SshError::Secret(e)),
                }
            };
            let passphrase_ref = passphrase.as_deref();
            let key_pair = load_secret_key(key_path, passphrase_ref)?;
            let hash = if key_pair.algorithm().is_rsa() {
                Some(
                    session
                        .best_supported_rsa_hash()
                        .await?
                        .flatten()
                        .unwrap_or(HashAlg::Sha512),
                )
            } else {
                None
            };
            session
                .authenticate_publickey(
                    &server.username,
                    PrivateKeyWithHashAlg::new(Arc::new(key_pair), hash),
                )
                .await?
        }
    };

    if !authed.success() {
        return Err(SshError::AuthFailed(server.username.clone()));
    }

    Ok(session)
}

pub async fn approve_host_key(
    review: HostKeyChallenge,
    host_keys: Arc<Mutex<HostKeyStore>>,
) -> Result<(), SshError> {
    // Complete a fresh key exchange to prove key possession. This path never
    // reaches the authentication logic or reads stored credentials.
    let session = connect_transport(
        &review.host,
        review.port,
        host_keys.clone(),
        Some(review.clone()),
    )
    .await?;
    let _ = session
        .disconnect(russh::Disconnect::ByApplication, "", "English")
        .await;
    host_keys.lock().await.save_reviewed_key(&review)?;
    Ok(())
}

async fn connect_transport(
    host: &str,
    port: u16,
    host_keys: Arc<Mutex<HostKeyStore>>,
    review: Option<HostKeyChallenge>,
) -> Result<SshSession, SshError> {
    if host.is_empty() || host.len() > 253 || port == 0
        || host.chars().any(|c| c.is_control() || c.is_whitespace() || matches!(c, '/' | '\\' | '@' | '?' | '#'))
    {
        return Err(SshError::Message("Enter an SSH hostname or IP address and a valid port.".into()));
    }
    let mut preferred = russh::Preferred::default();
    // Preserve the previous client's SHA-2 requirement for RSA host keys.
    preferred
        .key
        .to_mut()
        .retain(|algorithm| !matches!(algorithm, Algorithm::Rsa { hash: None }));
    let config = Arc::new(client::Config {
        keepalive_interval: Some(Duration::from_secs(30)),
        keepalive_max: 3,
        preferred,
        ..Default::default()
    });
    let handler = SshHandler {
        host: host.to_owned(),
        port,
        host_keys,
        review,
    };
    tokio::time::timeout(
        Duration::from_secs(15),
        client::connect(config, (host, port), handler),
    )
    .await
    .map_err(|_| SshError::Message("SSH key exchange timed out.".into()))?
}

/// Stream access-log lines from `tail -n 500 -F` on a dedicated SSH channel.
pub async fn start_tail_follow(
    session: &SshSession,
    log_path: &str,
) -> Result<tokio::sync::mpsc::Receiver<Result<String, String>>, SshError> {
    crate::ssh::validate_remote_path(log_path).map_err(SshError::Message)?;
    let path = crate::ssh::quote_arg(log_path);
    let cmd = format!("tail -n 500 -F -- {path} 2>&1");
    start_command_follow(session, &cmd).await
}

/// Follow a remote command (tail, journalctl, docker logs). Bounded channel drops
/// lines when the collector falls behind.
pub async fn start_command_follow(
    session: &SshSession,
    cmd: &str,
) -> Result<tokio::sync::mpsc::Receiver<Result<String, String>>, SshError> {
    let mut channel = session.channel_open_session().await?;
    channel.exec(false, cmd.to_string()).await?;
    let (tx, rx) = tokio::sync::mpsc::channel(2048);
    tauri::async_runtime::spawn(async move {
        let mut buf = String::new();
        while let Some(msg) = channel.wait().await {
            match msg {
                ChannelMsg::Data { data } => {
                    buf.push_str(&String::from_utf8_lossy(&data));
                    while let Some(pos) = buf.find('\n') {
                        let line = buf[..pos].trim_end_matches('\r').to_string();
                        buf = buf[pos + 1..].to_string();
                        if line.is_empty() {
                            continue;
                        }
                        let item = if line.contains("Permission denied")
                            || line.contains("cannot open")
                            || line.contains("No such file")
                        {
                            Err(line)
                        } else {
                            Ok(line)
                        };
                        match tx.try_send(item) {
                            Ok(()) => {}
                            Err(tokio::sync::mpsc::error::TrySendError::Full(_)) => {}
                            Err(tokio::sync::mpsc::error::TrySendError::Closed(_)) => return,
                        }
                    }
                }
                ChannelMsg::ExitStatus { exit_status } => {
                    if exit_status != 0 {
                        let _ = tx
                            .try_send(Err(format!("follow exited with status {exit_status}")))
                            .ok();
                    }
                    break;
                }
                ChannelMsg::Eof => break,
                _ => {}
            }
        }
    });
    Ok(rx)
}

pub async fn run_command_bytes(session: &SshSession, command: &str) -> Result<Vec<u8>, SshError> {
    let mut channel = session.channel_open_session().await?;
    channel.exec(true, command).await?;
    let mut output = Vec::new();
    loop {
        match channel.wait().await {
            Some(ChannelMsg::Data { data }) => output.extend_from_slice(&data),
            Some(ChannelMsg::ExitStatus { exit_status }) => {
                if exit_status != 0 && output.is_empty() {
                    return Err(SshError::Command(format!(
                        "exit status {exit_status} for `{command}`"
                    )));
                }
                break;
            }
            Some(ChannelMsg::Eof) | None => break,
            _ => {}
        }
    }
    Ok(output)
}

/// Like [`run_command`], but stderr is kept and the command text is not returned.
/// Redis uses this so a refused connection is visible and a password in the command is not.
pub async fn run_command_merged(session: &SshSession, command: &str) -> Result<String, SshError> {
    let joined = tokio::time::timeout(Duration::from_secs(8), async {
        let mut channel = session.channel_open_session().await?;
        channel.exec(true, command).await?;
        let mut output = String::new();
        loop {
            match channel.wait().await {
                Some(ChannelMsg::Data { data }) => {
                    output.push_str(&String::from_utf8_lossy(&data));
                }
                Some(ChannelMsg::ExtendedData { data, .. }) => {
                    output.push_str(&String::from_utf8_lossy(&data));
                }
                Some(ChannelMsg::ExitStatus { exit_status }) => {
                    if exit_status != 0 {
                        if output.trim().is_empty() {
                            output = format!("exit status {exit_status}");
                        }
                        return Err(SshError::Command(output));
                    }
                    break;
                }
                Some(ChannelMsg::Eof) | None => break,
                _ => {}
            }
        }
        Ok(output)
    })
    .await;
    match joined {
        Ok(result) => result,
        Err(_) => Err(SshError::Command("timed out".into())),
    }
}

pub async fn run_command(session: &SshSession, command: &str) -> Result<String, SshError> {
    let mut channel = session.channel_open_session().await?;
    channel.exec(true, command).await?;
    let mut output = String::new();
    loop {
        match channel.wait().await {
            Some(ChannelMsg::Data { data }) => {
                output.push_str(&String::from_utf8_lossy(&data));
            }
            Some(ChannelMsg::ExitStatus { exit_status }) => {
                if exit_status != 0 && output.is_empty() {
                    return Err(SshError::Command(format!(
                        "exit status {} for `{}`",
                        exit_status,
                        command
                    )));
                }
                break;
            }
            Some(ChannelMsg::Eof) | None => break,
            _ => {}
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use russh::keys::{ssh_key::LineEnding, PrivateKey};
    use russh::server;
    use russh::{Channel, ChannelId};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::net::TcpListener;

    struct FixtureHandler(Arc<AtomicUsize>);

    impl server::Handler for FixtureHandler {
        type Error = russh::Error;

        async fn auth_password(&mut self, _: &str, _: &str) -> Result<server::Auth, Self::Error> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(server::Auth::Accept)
        }

        async fn auth_publickey(
            &mut self,
            _: &str,
            key: server::VerifiedPublicKey<'_>,
        ) -> Result<server::Auth, Self::Error> {
            if let Algorithm::Rsa { hash } = key.algorithm {
                assert_eq!(*hash, Some(HashAlg::Sha512));
            }
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(server::Auth::Accept)
        }

        async fn channel_open_session(
            &mut self,
            _: Channel<server::Msg>,
            reply: server::ChannelOpenHandle,
            _: &mut server::Session,
        ) -> Result<(), Self::Error> {
            reply.accept().await;
            Ok(())
        }

        async fn exec_request(
            &mut self,
            channel: ChannelId,
            command: &[u8],
            session: &mut server::Session,
        ) -> Result<(), Self::Error> {
            assert_eq!(command, b"fixture-command");
            session.channel_success(channel)?;
            session.data(channel, "fixture-output")?;
            session.exit_status_request(channel, 0)?;
            session.eof(channel)
        }
    }

    fn fixture_key() -> Arc<server::Config> {
        Arc::new(server::Config {
            keys: vec![PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap()],
            ..Default::default()
        })
    }

    async fn challenged(
        record: &ServerRecord,
        store: Arc<Mutex<HostKeyStore>>,
    ) -> HostKeyChallenge {
        match connect(record, Some("fixture-password".into()), None, store).await {
            Err(error) => error.host_key_challenge().expect("host key challenge").clone(),
            Ok(_) => panic!("unapproved host reached authentication"),
        }
    }

    #[tokio::test]
    async fn ssh_host_approval_precedes_authentication_and_rejects_stale_rotations() {
        let keys = Arc::new(Mutex::new(fixture_key()));
        let attempts = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let record = ServerRecord {
            id: "host-key-fixture".into(),
            name: "Host key fixture".into(),
            host: "127.0.0.1".into(),
            port: listener.local_addr().unwrap().port(),
            username: "fixture-user".into(),
            auth_type: AuthType::Password,
            key_path: None,
            labels: Vec::new(),
        };
        let server_keys = keys.clone();
        let server_attempts = attempts.clone();
        let server_task = tokio::spawn(async move {
            while let Ok((socket, _)) = listener.accept().await {
                let config = server_keys.lock().await.clone();
                let handler = FixtureHandler(server_attempts.clone());
                tokio::spawn(async move {
                    if let Ok(session) = server::run_stream(config, socket, handler).await {
                        let _ = session.await;
                    }
                });
            }
        });

        let path = std::env::temp_dir().join(format!("tracelyn-host-key-{}.json", uuid::Uuid::new_v4()));
        let store = Arc::new(Mutex::new(HostKeyStore::load_from(path.clone()).unwrap()));
        let initial = challenged(&record, store.clone()).await;
        assert_eq!(initial.previous_fingerprint, None);
        assert_eq!(challenged(&record, store.clone()).await.fingerprint, initial.fingerprint);
        assert!(!path.exists());
        assert_eq!(attempts.load(Ordering::SeqCst), 0);

        approve_host_key(initial.clone(), store.clone()).await.unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 0);
        let saved = fs::read(&path).unwrap();
        let store = Arc::new(Mutex::new(HostKeyStore::load_from(path.clone()).unwrap()));
        let session = connect(&record, Some("fixture-password".into()), None, store.clone()).await.unwrap();
        session.disconnect(russh::Disconnect::ByApplication, "", "English").await.unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 1);

        *keys.lock().await = fixture_key();
        let stale = challenged(&record, store.clone()).await;
        assert_eq!(stale.previous_fingerprint.as_deref(), Some(initial.fingerprint.as_str()));
        *keys.lock().await = fixture_key();
        assert!(matches!(
            approve_host_key(stale, store.clone()).await,
            Err(SshError::HostKey(HostKeyError::ReviewChanged))
        ));
        assert_eq!(fs::read(&path).unwrap(), saved);
        assert_eq!(attempts.load(Ordering::SeqCst), 1);

        let current = challenged(&record, store.clone()).await;
        approve_host_key(current.clone(), store.clone()).await.unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
        assert!(matches!(
            approve_host_key(current, store.clone()).await,
            Err(SshError::HostKey(HostKeyError::ReviewChanged))
        ));
        let reloaded = Arc::new(Mutex::new(HostKeyStore::load_from(path.clone()).unwrap()));
        let session = connect(&record, Some("fixture-password".into()), None, reloaded.clone()).await.unwrap();
        session.disconnect(russh::Disconnect::ByApplication, "", "English").await.unwrap();
        assert_eq!(attempts.load(Ordering::SeqCst), 2);

        let key_path = path.with_extension("fixture-key");
        let passphrase = "fixture-key-passphrase";
        let key_record = ServerRecord {
            auth_type: AuthType::Key,
            key_path: Some(key_path.to_string_lossy().into_owned()),
            ..record
        };
        for algorithm in [Algorithm::Ed25519, Algorithm::Rsa { hash: None }] {
            let encrypted_key = PrivateKey::random(&mut rand::rng(), algorithm)
                .unwrap()
                .encrypt(&mut rand::rng(), passphrase)
                .unwrap();
            let encoded = encrypted_key.to_openssh(LineEnding::LF).unwrap();
            fs::write(&key_path, encoded.as_bytes()).unwrap();
            let authenticated =
                connect(&key_record, None, Some(passphrase.into()), reloaded.clone()).await;
            fs::remove_file(&key_path).unwrap();
            let session = authenticated.unwrap();
            assert_eq!(
                run_command(&session, "fixture-command").await.unwrap(),
                "fixture-output"
            );
            session
                .disconnect(russh::Disconnect::ByApplication, "", "English")
                .await
                .unwrap();
        }
        assert_eq!(attempts.load(Ordering::SeqCst), 4);

        server_task.abort();
        fs::remove_file(path).unwrap();
    }
}
