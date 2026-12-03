use super::{map_err, UpsertServerInput};
use crate::config::{ConfigStore, ServerRecord};
use crate::secrets::{server_accounts, with_credential_changes, SecretKind};

pub(super) fn save(
    config: &mut ConfigStore,
    input: UpsertServerInput,
) -> Result<ServerRecord, String> {
    let id = match input.id {
        Some(id) => {
            config.get_server(&id).map_err(map_err)?;
            id
        }
        None => uuid::Uuid::new_v4().to_string(),
    };
    let mut staged = config.clone();
    let record = staged
        .upsert_server(ServerRecord {
            id,
            name: input.name,
            host: input.host,
            port: input.port,
            username: input.username,
            auth_type: input.auth_type,
            key_path: input.key_path,
            labels: input.labels,
        })
        .map_err(map_err)?;
    let changes: Vec<_> = [
        (SecretKind::Password, input.password.as_deref()),
        (SecretKind::KeyPassphrase, input.key_passphrase.as_deref()),
    ]
    .into_iter()
    .filter_map(|(kind, value)| {
        value
            .filter(|value| !value.is_empty())
            .map(|value| (kind.account(&record.id), Some(value)))
    })
    .collect();
    with_credential_changes(&changes, || {
        staged.save().map_err(map_err)?;
        *config = staged;
        Ok(record)
    })
}

pub(super) fn remove(config: &mut ConfigStore, id: &str) -> Result<(), String> {
    if config.pending_infra_removals().contains(id) {
        return Ok(());
    }
    let mut staged = config.clone();
    staged.delete_server(id).map_err(map_err)?;
    let changes: Vec<_> = server_accounts(id)
        .into_iter()
        .map(|account| (account, None))
        .collect();
    with_credential_changes(&changes, || {
        staged.save().map_err(map_err)?;
        *config = staged;
        Ok(())
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use crate::config::AuthType;
    use crate::secrets::{credential_entry, get_secret, infra_account, set_secret, SecretError};
    use std::fs;
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;

    struct Cleanup {
        paths: Vec<PathBuf>,
        server: Option<String>,
    }

    impl Drop for Cleanup {
        fn drop(&mut self) {
            if let Some(server) = &self.server {
                for account in server_accounts(server) {
                    if let Ok(entry) = credential_entry(&account) {
                        let _ = entry.delete_credential();
                    }
                }
            }
            for path in &self.paths {
                let _ = fs::remove_file(path);
            }
        }
    }

    fn input(
        id: Option<&str>,
        name: &str,
        password: Option<&str>,
        passphrase: Option<&str>,
    ) -> UpsertServerInput {
        UpsertServerInput {
            id: id.map(str::to_owned),
            name: name.into(),
            host: "fixture.invalid".into(),
            port: 22,
            username: "fixture".into(),
            auth_type: AuthType::Password,
            key_path: None,
            labels: Vec::new(),
            password: password.map(str::to_owned),
            key_passphrase: passphrase.map(str::to_owned),
        }
    }

    #[test]
    fn windows_profile_and_credentials_survive_failed_edit_and_removal() {
        let path = std::env::temp_dir()
            .join(format!("tracelyn-profile-{}.json", uuid::Uuid::new_v4()));
        let backup = path.with_extension("backup.json");
        let mut cleanup = Cleanup {
            paths: vec![path.clone(), backup.clone()],
            server: None,
        };
        let mut config = ConfigStore::load_from(path.clone()).unwrap();
        let record = save(
            &mut config,
            input(None, "initial profile", Some("fixture-original"), Some("fixture-passphrase")),
        ).unwrap();
        let id = &record.id;
        cleanup.server = Some(id.clone());
        set_secret(id, SecretKind::RedisUsername, "fixture-redis-user").unwrap();
        set_secret(id, SecretKind::SudoPassword, "fixture-sudo").unwrap();
        let infra = credential_entry(&infra_account(id, "mysql")).unwrap();
        infra.set_password("fixture-infra").unwrap();
        fs::copy(&path, &backup).unwrap();
        let original = fs::read_to_string(&backup).unwrap();
        assert!(!original.contains("fixture-original"));
        assert!(!original.contains("fixture-passphrase"));

        // FILE_SHARE_READ allows verification reads and prevents replacement while open.
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&path)
            .unwrap();
        let edit = input(
            Some(id), "edited profile", Some("fixture-new"), Some("fixture-new-passphrase"),
        );
        assert!(save(&mut config, edit).is_err());
        assert!(remove(&mut config, id).is_err());
        assert!(config.pending_infra_removals().is_empty());
        assert_eq!(config.get_server(id).unwrap().name, "initial profile");
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert_eq!(get_secret(id, SecretKind::Password).unwrap(), "fixture-original");
        assert_eq!(get_secret(id, SecretKind::KeyPassphrase).unwrap(), "fixture-passphrase");
        assert_eq!(get_secret(id, SecretKind::RedisUsername).unwrap(), "fixture-redis-user");
        assert_eq!(get_secret(id, SecretKind::SudoPassword).unwrap(), "fixture-sudo");
        assert_eq!(infra.get_password().unwrap(), "fixture-infra");
        drop(locked);

        save(
            &mut config,
            input(Some(id), "edited profile", Some("fixture-updated-\u{03bb}"), Some("")),
        ).unwrap();
        let mut reloaded = ConfigStore::load_from(path.clone()).unwrap();
        assert_eq!(reloaded.get_server(id).unwrap().name, "edited profile");
        assert_eq!(get_secret(id, SecretKind::Password).unwrap(), "fixture-updated-\u{03bb}");
        assert_eq!(get_secret(id, SecretKind::KeyPassphrase).unwrap(), "fixture-passphrase");
        remove(&mut reloaded, id).unwrap();
        remove(&mut reloaded, id).unwrap();
        assert!(matches!(
            get_secret(id, SecretKind::Password),
            Err(SecretError::NotFound(_))
        ));
        for account in server_accounts(id) {
            assert!(matches!(
                credential_entry(&account).unwrap().get_secret(),
                Err(keyring::Error::NoEntry)
            ));
        }
        let reloaded = ConfigStore::load_from(path).unwrap();
        assert!(reloaded.get_server(id).is_err());
        assert!(reloaded.pending_infra_removals().contains(id));
    }
}
