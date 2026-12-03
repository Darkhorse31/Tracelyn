use super::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Default)]
struct FixtureVault {
    values: RefCell<HashMap<String, Vec<u8>>>,
    unavailable: Cell<bool>,
    failed_writes: RefCell<Vec<usize>>,
    writes: Cell<usize>,
}

fn unavailable() -> keyring::Error {
    keyring::Error::NoStorageAccess(Box::new(std::io::Error::other("fixture unavailable")))
}

impl CredentialVault for FixtureVault {
    fn backup(&self, account: &str) -> Result<Option<Vec<u8>>, SecretError> {
        if self.unavailable.get() {
            return Err(unavailable().into());
        }
        Ok(self.values.borrow().get(account).cloned())
    }

    fn write_password(&self, account: &str, password: &str) -> Result<(), SecretError> {
        self.restore(account, Some(password.as_bytes()))
    }

    fn restore(&self, account: &str, value: Option<&[u8]>) -> Result<(), SecretError> {
        let attempt = self.writes.get() + 1;
        self.writes.set(attempt);
        if self.failed_writes.borrow().contains(&attempt) {
            return Err(unavailable().into());
        }
        let mut values = self.values.borrow_mut();
        match value {
            Some(value) => { values.insert(account.to_owned(), value.to_vec()); }
            None => { values.remove(account); }
        }
        Ok(())
    }
}

#[test]
fn only_missing_entries_are_treated_as_absent() {
    assert!(optional::<String>(Err(keyring::Error::NoEntry)).unwrap().is_none());
    assert!(matches!(
        optional::<String>(Err(unavailable())),
        Err(SecretError::Keyring(keyring::Error::NoStorageAccess(_)))
    ));
}

#[test]
fn unavailable_vault_leaves_all_changes_unapplied() {
    let vault = FixtureVault::default();
    vault.unavailable.set(true);
    let result = apply_changes(&vault, &mut Vec::new(), &[("password".into(), Some("new"))], || -> Result<(), String> {
        panic!("profile must not be committed with an unavailable vault");
    });
    assert!(result.unwrap_err().contains("secure storage"));
    assert_eq!(vault.writes.get(), 0);
}

#[test]
fn partial_credential_write_and_removal_can_be_retried() {
    let vault = FixtureVault::default();
    let mut pending = Vec::new();
    let save = [("password".into(), Some("new-password")), ("passphrase".into(), Some("new-passphrase"))];
    vault.failed_writes.replace(vec![2]);
    assert!(apply_changes(&vault, &mut pending, &save, || Ok(())).is_err());
    assert!(vault.values.borrow().is_empty());
    assert!(pending.is_empty());
    apply_changes(&vault, &mut pending, &save, || Ok(())).unwrap();
    let saved = vault.values.borrow().clone();

    let remove = [("password".into(), None), ("passphrase".into(), None)];
    vault.failed_writes.replace(vec![vault.writes.get() + 2]);
    assert!(apply_changes(&vault, &mut pending, &remove, || Ok(())).is_err());
    assert_eq!(*vault.values.borrow(), saved);
    apply_changes(&vault, &mut pending, &remove, || Ok(())).unwrap();
    apply_changes(&vault, &mut pending, &remove, || Ok(())).unwrap();
    assert!(vault.values.borrow().is_empty());
}

#[test]
fn failed_rollback_is_kept_for_recovery_before_the_next_write() {
    let vault = FixtureVault::default();
    vault.values.borrow_mut().insert("password".into(), b"old".to_vec());
    vault.failed_writes.replace(vec![2]);
    let mut pending = Vec::new();
    let result = apply_changes(&vault, &mut pending, &[("password".into(), Some("new"))], || {
        Err::<(), _>("profile write failed".into())
    });
    assert!(result.unwrap_err().contains("could not be rolled back"));
    assert_eq!(pending.len(), 1);
    assert_eq!(vault.backup("password").unwrap().as_deref(), Some(b"new".as_slice()));
    apply_changes(&vault, &mut pending, &[], || {
        assert_eq!(vault.backup("password").unwrap().as_deref(), Some(b"old".as_slice()));
        Ok(())
    }).unwrap();
    assert!(pending.is_empty());
}
