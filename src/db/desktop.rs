use std::path::PathBuf;

use anyhow::Result;
use cocoon::MiniCocoon;
use redb::{Database, ReadableDatabase, ReadableTable, TableDefinition};

use crate::db::db_trait::SecureStorage;

const KV_TABLE: TableDefinition<&[u8], &[u8]> = TableDefinition::new("kv_store");

pub struct DesktopStorage {
    db: Database,
    cocoon: MiniCocoon,
    account_id: String,
}

impl DesktopStorage {
    fn make_account_key(&self, key: &[u8]) -> Vec<u8> {
        // Prefix key with account_id for scoping
        let mut account_key = self.account_id.as_bytes().to_vec();
        account_key.push(b':');
        account_key.extend_from_slice(key);
        account_key
    }

    const VERIFICATION_KEY: &'static [u8] = b"__password_check__";
    const VERIFICATION_VALUE: &'static [u8] = b"valid";

    fn verify_password(&self) -> Result<()> {
        match self.get(Self::VERIFICATION_KEY)? {
            Some(value) => {
                if value == Self::VERIFICATION_VALUE {
                    Ok(())
                } else {
                    Err(anyhow::anyhow!(
                        "Invalid password - decryption verification failed"
                    ))
                }
            }
            None => Ok(()),
        }
    }

    fn write_verification_marker(&mut self) -> Result<()> {
        self.set(Self::VERIFICATION_KEY, Self::VERIFICATION_VALUE)
    }
}

impl SecureStorage for DesktopStorage {
    fn open(path: PathBuf, account_id: &str, key: &[u8; 32]) -> Result<Self> {
        // Create account-specific database file
        let db_filename = format!("{}.db", account_id);
        let db_path = path.join(db_filename);
        let db_exists = db_path.exists();

        let db = Database::create(&db_path)?;
        let cocoon = MiniCocoon::from_key(key, &[0u8; 32]);

        let mut storage = Self {
            db,
            cocoon,
            account_id: account_id.to_string(),
        };

        // Verify password if database already exists
        if db_exists {
            storage.verify_password()?;
        } else {
            // New database - write verification marker
            storage.write_verification_marker()?;
        }

        Ok(storage)
    }

    fn set(&mut self, key: &[u8], value: &[u8]) -> Result<()> {
        let account_key = self.make_account_key(key);
        // Encrypt with THIS account's key
        let encrypted = self
            .cocoon
            .wrap(value)
            .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(KV_TABLE)?;
            table.insert(account_key.as_slice(), encrypted.as_slice())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>> {
        let account_key = self.make_account_key(key);
        let read_txn = self.db.begin_read()?;
        let table = read_txn.open_table(KV_TABLE)?;

        if let Some(encrypted) = table.get(account_key.as_slice())? {
            // Decrypt with THIS account's key
            let decrypted = self
                .cocoon
                .unwrap(encrypted.value())
                .map_err(|e| anyhow::anyhow!("Decryption failed: {:?}", e))?;
            Ok(Some(decrypted))
        } else {
            Ok(None)
        }
    }

    fn delete(&mut self, key: &[u8]) -> Result<()> {
        let account_key = self.make_account_key(key);
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(KV_TABLE)?;
            table.remove(account_key.as_slice())?;
        }
        write_txn.commit()?;
        Ok(())
    }

    fn keys(&self, prefix: Option<&[u8]>) -> Result<Vec<Vec<u8>>> {
        let read_txn = self.db.begin_read()?;
        let table = read_txn.open_table(KV_TABLE)?;
        let mut keys = Vec::new();

        let account_prefix = format!("{}:", self.account_id);
        let account_prefix_bytes = account_prefix.as_bytes();

        for item in table.iter()? {
            let (key, _) = item?;
            let key_bytes = key.value();

            // Only include keys for THIS account
            if key_bytes.starts_with(account_prefix_bytes) {
                // Strip account prefix to return original key
                let actual_key = &key_bytes[account_prefix_bytes.len()..];

                if let Some(pfx) = prefix {
                    if actual_key.starts_with(pfx) {
                        keys.push(actual_key.to_vec());
                    }
                } else {
                    keys.push(actual_key.to_vec());
                }
            }
        }

        Ok(keys)
    }

    fn contains(&self, key: &[u8]) -> Result<bool> {
        Ok(self.get(key)?.is_some())
    }

    fn batch_set(&mut self, items: &[(&[u8], &[u8])]) -> Result<()> {
        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(KV_TABLE)?;
            for (key, value) in items {
                let account_key = self.make_account_key(key);
                // Each value encrypted with THIS account's key
                let encrypted = self
                    .cocoon
                    .wrap(value)
                    .map_err(|e| anyhow::anyhow!("Encryption failed: {:?}", e))?;
                table.insert(account_key.as_slice(), encrypted.as_slice())?;
            }
        }
        write_txn.commit()?;
        Ok(())
    }

    fn clear(&mut self) -> Result<()> {
        let account_prefix = format!("{}:", self.account_id);
        let account_prefix_bytes = account_prefix.as_bytes();

        let write_txn = self.db.begin_write()?;
        {
            let mut table = write_txn.open_table(KV_TABLE)?;

            // Collect keys to delete (only for this account)
            let keys_to_delete: Vec<_> = table
                .iter()?
                .filter_map(|item| {
                    let (key, _) = item.ok()?;
                    let key_bytes = key.value();
                    if key_bytes.starts_with(account_prefix_bytes) {
                        Some(key_bytes.to_vec())
                    } else {
                        None
                    }
                })
                .collect();

            // Delete them
            for key in keys_to_delete {
                table.remove(key.as_slice())?;
            }
        }
        write_txn.commit()?;
        Ok(())
    }
}
