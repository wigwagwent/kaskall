use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::db::db_trait::{KeyManager, SecureStorage};

/// High-level storage manager combining key management and storage
pub struct StorageManager<K: KeyManager, S: SecureStorage> {
    key_manager: K,
    storage: Option<S>,
    current_account: Option<String>,
    master_key: Option<[u8; 32]>,
}

impl<K: KeyManager, S: SecureStorage> StorageManager<K, S> {
    pub fn new(key_manager: K) -> Self {
        Self {
            key_manager,
            storage: None,
            current_account: None,
            master_key: None,
        }
    }

    /// Unlock a specific account with keyring
    pub fn unlock_account_with_keyring(
        &mut self,
        account_id: &str,
        storage_path: PathBuf,
    ) -> Result<()> {
        let key = self.key_manager.load_from_keyring(account_id)?;
        let storage = S::open(storage_path, account_id, &key)?;

        self.master_key = Some(key);
        self.current_account = Some(account_id.to_string());
        self.storage = Some(storage);
        Ok(())
    }

    /// Unlock a specific account with password
    pub fn unlock_account_with_password(
        &mut self,
        account_id: &str,
        storage_path: PathBuf,
        password: &str,
    ) -> Result<()> {
        let key = self
            .key_manager
            .derive_from_password(account_id, password)?;
        let storage = S::open(storage_path, account_id, &key)?;

        self.master_key = Some(key);
        self.current_account = Some(account_id.to_string());
        self.storage = Some(storage);
        Ok(())
    }

    /// Unlock with hybrid approach (keyring first, password fallback)
    pub fn unlock_account_hybrid(
        &mut self,
        account_id: &str,
        storage_path: PathBuf,
        password: &str,
    ) -> Result<()> {
        let key = match self.key_manager.load_from_keyring(account_id) {
            Ok(k) => k,
            Err(_) => {
                let k = self
                    .key_manager
                    .derive_from_password(account_id, password)?;
                // Save for next time
                let _ = self.key_manager.save_to_keyring(account_id, &k);
                k
            }
        };

        let storage = S::open(storage_path, account_id, &key)?;
        self.master_key = Some(key);
        self.current_account = Some(account_id.to_string());
        self.storage = Some(storage);
        Ok(())
    }

    /// Get currently unlocked account
    pub fn current_account(&self) -> Option<&str> {
        self.current_account.as_deref()
    }

    pub fn store<T: Serialize>(&mut self, key: &str, value: &T) -> Result<()> {
        let storage = self.storage.as_mut().context("Storage not unlocked")?;
        let serialized = serde_json::to_vec(value)?;
        storage.set(key.as_bytes(), &serialized)
    }

    pub fn load<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Result<Option<T>> {
        let storage = self.storage.as_ref().context("Storage not unlocked")?;
        if let Some(data) = storage.get(key.as_bytes())? {
            Ok(Some(serde_json::from_slice(&data)?))
        } else {
            Ok(None)
        }
    }

    pub fn lock_account(&mut self) {
        self.storage = None; // Drops the storage, releasing the redb lock
        self.current_account = None;
        self.master_key = None;
    }

    /// Check if an account is currently unlocked
    pub fn is_unlocked(&self) -> bool {
        self.storage.is_some()
    }

    pub fn create_account(
        &mut self,
        account_id: &str,
        storage_path: PathBuf,
        password: Option<&str>,
    ) -> Result<()> {
        // Generate or derive key
        let key = if let Some(pwd) = password {
            self.key_manager.derive_from_password(account_id, pwd)?
        } else {
            // Generate random key
            let random_key: [u8; 32] = rand::random();
            random_key
        };

        // Save to keyring if available
        let _ = self.key_manager.save_to_keyring(account_id, &key);

        // Open storage
        let storage = S::open(storage_path, account_id, &key)?;

        self.storage = Some(storage);
        self.master_key = Some(key);
        self.current_account = Some(account_id.to_string());

        Ok(())
    }
}
