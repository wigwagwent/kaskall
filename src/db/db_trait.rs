use std::path::PathBuf;

use anyhow::Result;

/// Trait for managing master encryption keys per account
pub trait KeyManager: Send + Sync {
    /// Initialize or load the master key for a specific account
    fn initialize(&mut self, account_id: &str, password: Option<&str>) -> Result<[u8; 32]>;

    /// Check if a key exists in secure storage for this account
    fn has_key(&self, account_id: &str) -> bool;

    /// Save the master key to platform keyring for this account
    fn save_to_keyring(&self, account_id: &str, key: &[u8; 32]) -> Result<()>;

    /// Load the master key from platform keyring for this account
    fn load_from_keyring(&self, account_id: &str) -> Result<[u8; 32]>;

    /// Derive key from password for this account (uses account-specific salt)
    fn derive_from_password(&self, account_id: &str, password: &str) -> Result<[u8; 32]>;

    /// Get or create a unique salt for this account
    fn get_account_salt(&self, account_id: &str) -> Result<[u8; 32]>;
}

/// Trait for encrypted key-value storage operations per account
pub trait SecureStorage: Send + Sync {
    /// Initialize storage with encryption key and account context
    fn open(path: PathBuf, account_id: &str, key: &[u8; 32]) -> Result<Self>
    where
        Self: Sized;

    /// Store a value with a key (scoped to current account)
    fn set(&mut self, key: &[u8], value: &[u8]) -> Result<()>;

    /// Retrieve a value by key (scoped to current account)
    fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>>;

    /// Delete a key-value pair (scoped to current account)
    fn delete(&mut self, key: &[u8]) -> Result<()>;

    /// List all keys (scoped to current account)
    fn keys(&self, prefix: Option<&[u8]>) -> Result<Vec<Vec<u8>>>;

    /// Check if a key exists (scoped to current account)
    fn contains(&self, key: &[u8]) -> Result<bool>;

    /// Batch operations
    fn batch_set(&mut self, items: &[(&[u8], &[u8])]) -> Result<()>;

    /// Clear all data for this account
    fn clear(&mut self) -> Result<()>;
}
