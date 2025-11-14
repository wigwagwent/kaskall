use anyhow::{Context, Result};
use argon2::password_hash::SaltString;
use argon2::{Argon2, PasswordHasher};
use keyring::Entry;
use std::path::PathBuf;

use crate::db::db_trait::KeyManager;

pub struct DesktopKeyManager {
    app_name: String,
    salt_storage_path: PathBuf,
    // data_storage_path: PathBuf,
}

impl DesktopKeyManager {
    pub fn new(app_name: String, salt_storage_path: PathBuf, data_storage_path: PathBuf) -> Self {
        std::fs::create_dir_all(&salt_storage_path).ok();
        std::fs::create_dir_all(&data_storage_path).ok();
        Self {
            app_name,
            salt_storage_path,
            // data_storage_path,
        }
    }

    fn get_keyring_entry(&self, account_id: &str) -> Result<Entry> {
        Ok(Entry::new(
            &self.app_name,
            &format!("account_{}", account_id),
        )?)
    }

    fn get_salt_path(&self, account_id: &str) -> PathBuf {
        self.salt_storage_path.join(format!("{}.salt", account_id))
    }
}

impl KeyManager for DesktopKeyManager {
    fn initialize(&mut self, account_id: &str, password: Option<&str>) -> Result<[u8; 32]> {
        // Every account has salt even if keyring not using it
        let _ = self.get_account_salt(account_id)?;

        if let Some(pwd) = password {
            self.derive_from_password(account_id, pwd)
        } else {
            self.load_from_keyring(account_id)
        }
    }

    fn has_key(&self, account_id: &str) -> bool {
        self.get_keyring_entry(account_id)
            .ok()
            .and_then(|e| e.get_password().ok())
            .is_some()
    }

    fn save_to_keyring(&self, account_id: &str, key: &[u8; 32]) -> Result<()> {
        let entry = self.get_keyring_entry(account_id)?;
        entry.set_password(&hex::encode(key))?;
        Ok(())
    }

    fn load_from_keyring(&self, account_id: &str) -> Result<[u8; 32]> {
        let entry = self.get_keyring_entry(account_id)?;
        let hex_key = entry.get_password()?;
        let bytes = hex::decode(hex_key)?;
        Ok(bytes
            .try_into()
            .map_err(|_| anyhow::anyhow!("Invalid key length"))?)
    }

    fn derive_from_password(&self, account_id: &str, password: &str) -> Result<[u8; 32]> {
        let salt = self.get_account_salt(account_id)?;
        let argon2 = Argon2::default();
        let salt_string = SaltString::encode_b64(&salt)
            .map_err(|e| anyhow::anyhow!("Salt encoding failed: {:?}", e))?;
        let hash = argon2
            .hash_password(password.as_bytes(), &salt_string)
            .map_err(|e| anyhow::anyhow!("Password hashing failed: {:?}", e))?;
        let hash_bytes = hash.hash.context("Hash generation failed")?;
        Ok(hash_bytes.as_bytes()[..32].try_into()?)
    }

    fn get_account_salt(&self, account_id: &str) -> Result<[u8; 32]> {
        let salt_path = self.get_salt_path(account_id);

        if salt_path.exists() {
            let bytes = std::fs::read(&salt_path)?;
            Ok(bytes.try_into().unwrap())
        } else {
            // Generate new salt for this account
            let salt: [u8; 32] = rand::random();
            std::fs::write(&salt_path, &salt)?;
            Ok(salt)
        }
    }
}
