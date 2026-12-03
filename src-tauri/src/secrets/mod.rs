use parking_lot::Mutex;
use thiserror::Error;

#[cfg(test)]
mod tests;

#[cfg(windows)]
const SERVICE: &str = "Tracelyn";
pub(crate) const INFRA_ENGINES: [&str; 4] = ["mysql", "postgres", "mongo", "rabbitmq"];
static PENDING_RESTORES: Mutex<Vec<CredentialSnapshot>> = Mutex::new(Vec::new());

#[derive(Debug, Error)]
pub enum SecretError {
    #[error("Windows Credential Manager error: {0}")]
    Keyring(#[from] keyring::Error),
    #[error("secret not found for {0}")]
    NotFound(String),
    #[cfg(not(windows))]
    #[error("Secure credential storage requires Windows Credential Manager.")]
    UnsupportedPlatform,
    #[error("A credential change could not be rolled back. Keep Tracelyn open and retry when Windows Credential Manager is available.")]
    RecoveryPending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKind {
    Password,
    KeyPassphrase,
    RedisPassword,
    RedisUsername,
    SudoPassword,
}

impl SecretKind {
    pub(crate) fn account(self, server_id: &str) -> String {
        let suffix = match self {
            SecretKind::Password => "password",
            SecretKind::KeyPassphrase => "key_passphrase",
            SecretKind::RedisPassword => "redis_password",
            SecretKind::RedisUsername => "redis_username",
            SecretKind::SudoPassword => "sudo_password",
        };
        format!("server:{}:{}", server_id, suffix)
    }
}

pub fn set_secret(server_id: &str, kind: SecretKind, value: &str) -> Result<(), SecretError> {
    let mut pending = PENDING_RESTORES.lock();
    recover(&NativeVault, &mut pending)?;
    NativeVault.write_password(&kind.account(server_id), value)
}

pub fn get_secret(server_id: &str, kind: SecretKind) -> Result<String, SecretError> {
    let account = kind.account(server_id);
    read_account(&account)?.ok_or(SecretError::NotFound(account))
}

pub(crate) fn infra_account(server_id: &str, engine: &str) -> String {
    format!("server:{server_id}:infra:{engine}")
}

pub(crate) fn server_accounts(server_id: &str) -> Vec<String> {
    [
        SecretKind::Password,
        SecretKind::KeyPassphrase,
        SecretKind::RedisPassword,
        SecretKind::RedisUsername,
        SecretKind::SudoPassword,
    ]
    .into_iter()
    .map(|kind| kind.account(server_id))
    .chain(INFRA_ENGINES.map(|engine| infra_account(server_id, engine)))
    .collect()
}

pub(crate) fn credential_entry(account: &str) -> Result<keyring::Entry, SecretError> {
    #[cfg(windows)]
    {
        Ok(keyring::Entry::new(SERVICE, account)?)
    }
    #[cfg(not(windows))]
    {
        let _ = account;
        Err(SecretError::UnsupportedPlatform)
    }
}

pub(crate) fn read_account(account: &str) -> Result<Option<String>, SecretError> {
    let mut pending = PENDING_RESTORES.lock();
    recover(&NativeVault, &mut pending)?;
    optional(credential_entry(account)?.get_password())
}

fn optional<T>(result: keyring::Result<T>) -> Result<Option<T>, SecretError> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

trait CredentialVault {
    fn backup(&self, account: &str) -> Result<Option<Vec<u8>>, SecretError>;
    fn write_password(&self, account: &str, password: &str) -> Result<(), SecretError>;
    fn restore(&self, account: &str, value: Option<&[u8]>) -> Result<(), SecretError>;
}

struct NativeVault;

impl CredentialVault for NativeVault {
    fn backup(&self, account: &str) -> Result<Option<Vec<u8>>, SecretError> {
        optional(credential_entry(account)?.get_secret())
    }

    fn write_password(&self, account: &str, password: &str) -> Result<(), SecretError> {
        Ok(credential_entry(account)?.set_password(password)?)
    }

    fn restore(&self, account: &str, value: Option<&[u8]>) -> Result<(), SecretError> {
        let entry = credential_entry(account)?;
        match value {
            Some(previous) => Ok(entry.set_secret(previous)?),
            None => optional(entry.delete_credential()).map(|_| ()),
        }
    }
}

struct CredentialSnapshot {
    account: String,
    value: Option<Vec<u8>>,
}

pub(crate) fn with_credential_changes<T>(
    changes: &[(String, Option<&str>)],
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    apply_changes(&NativeVault, &mut PENDING_RESTORES.lock(), changes, commit)
}

fn apply_changes<T>(
    vault: &impl CredentialVault,
    pending: &mut Vec<CredentialSnapshot>,
    changes: &[(String, Option<&str>)],
    commit: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    recover(vault, pending).map_err(|error| error.to_string())?;
    let snapshots: Vec<_> = changes
        .iter()
        .map(|(account, _)| {
            Ok(CredentialSnapshot {
                account: account.clone(),
                value: vault.backup(account)?,
            })
        })
        .collect::<Result<_, SecretError>>()
        .map_err(|error| error.to_string())?;
    let result = (|| {
        for ((account, value), snapshot) in changes.iter().zip(snapshots) {
            if value.is_none() && snapshot.value.is_none() {
                continue;
            }
            pending.push(snapshot);
            match value {
                Some(new_password) => vault.write_password(account, new_password),
                None => vault.restore(account, None),
            }
            .map_err(|error| error.to_string())?;
        }
        commit()
    })();
    match result {
        Ok(value) => {
            pending.clear();
            Ok(value)
        }
        Err(error) => match recover(vault, pending) {
            Ok(()) => Err(error),
            Err(recovery) => Err(format!("{error}. {recovery}")),
        },
    }
}

fn recover(
    vault: &impl CredentialVault,
    pending: &mut Vec<CredentialSnapshot>,
) -> Result<(), SecretError> {
    pending.retain(|snapshot| {
        vault
            .restore(&snapshot.account, snapshot.value.as_deref())
            .is_err()
    });
    if pending.is_empty() {
        Ok(())
    } else {
        Err(SecretError::RecoveryPending)
    }
}
