use anyhow::Result;
use log::{error, info};
use serde::{Deserialize, Serialize};

use crate::{
    FILES_DIR,
    app::{AppState, SnailCallApp, features::account_settings::GeneralAccountSettings},
    db::{desktop_key::DesktopKeyManager, high::StorageManager},
};

#[derive(Clone, Serialize, Deserialize)]
pub struct LoginSettings {
    pub account_name: String,
    pub allow_keyring: bool,
    pub require_password: bool,
}

impl Default for LoginSettings {
    fn default() -> Self {
        Self {
            account_name: String::new(),
            allow_keyring: false,
            require_password: true,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct AccountSettings {
    pub send_confirm_level: ConfirmationLevel,
}

impl Default for AccountSettings {
    fn default() -> Self {
        Self {
            send_confirm_level: ConfirmationLevel::TxFeesOnly,
        }
    }
}

pub struct CreateAccount {
    pub lginset: LoginSettings,
    pub accset: AccountSettings,
    pub password: Option<String>,
    account_verified: bool,
    password_verified: bool,
}

impl Default for CreateAccount {
    fn default() -> Self {
        Self {
            lginset: LoginSettings::default(),
            accset: AccountSettings::default(),
            password: None,
            account_verified: false,
            password_verified: false,
        }
    }
}

impl CreateAccount {
    pub fn validate(&mut self) -> bool {
        if self.validate_account_name().is_err() {
            return false;
        }

        if self.lginset.require_password {
            if self.validate_password().is_err() {
                return false;
            }
        }

        if self.lginset.allow_keyring == true {
            error!("Keyring support not implemented yet");
            return false;
        }

        true
    }

    pub fn validate_account_name(&mut self) -> Result<(), String> {
        if self.lginset.account_name.trim().is_empty() {
            return Err("Account name cannot be empty".to_string());
        }
        if self.lginset.account_name.len() < 3 {
            return Err("Account name must be at least 3 characters".to_string());
        }
        if self.lginset.account_name != self.lginset.account_name.trim() {
            return Err("Account name cannot have leading or trailing spaces".to_string());
        }
        self.account_verified = true;
        Ok(())
    }

    pub fn display_account_name_error(&self) -> bool {
        self.account_verified
    }

    pub fn validate_password(&mut self) -> Result<(), String> {
        if self.lginset.require_password {
            if let Some(pw) = &self.password {
                if pw.len() < 4 {
                    return Err("Password must be at 4 or more characters".to_string());
                }
            } else {
                return Err("Password is required".to_string());
            }
        }
        self.password_verified = true;
        Ok(())
    }

    pub fn display_password_error(&self) -> bool {
        self.password_verified
    }

    pub fn set_errors(&mut self) {
        self.password_verified = true;
        self.account_verified = true;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfirmationLevel {
    AskEverytime,
    TxFeesOnly,
    TxFeeAndHandshake,
    AllowAll,
}

impl ConfirmationLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AskEverytime => "Ask Everytime",
            Self::TxFeesOnly => "TX Fees Only",
            Self::TxFeeAndHandshake => "TX Fee + Handshake",
            Self::AllowAll => "Allow All",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Self::AskEverytime => "Confirm all actions",
            Self::TxFeesOnly => "Small network fees",
            Self::TxFeeAndHandshake => "Fees + 0.2 Kas handshake",
            Self::AllowAll => "Including payments",
        }
    }

    pub fn all() -> [Self; 4] {
        [
            Self::AskEverytime,
            Self::TxFeesOnly,
            Self::TxFeeAndHandshake,
            Self::AllowAll,
        ]
    }

    pub fn to_index(&self) -> usize {
        match self {
            Self::AskEverytime => 0,
            Self::TxFeesOnly => 1,
            Self::TxFeeAndHandshake => 2,
            Self::AllowAll => 3,
        }
    }

    pub fn from_index(index: usize) -> Self {
        match index {
            0 => Self::AskEverytime,
            1 => Self::TxFeesOnly,
            2 => Self::TxFeeAndHandshake,
            3 => Self::AllowAll,
            _ => Self::AskEverytime,
        }
    }
}

impl SnailCallApp {
    pub fn lock_account(&mut self) {
        if let Some(manager) = &mut self.storage_manager {
            manager.lock_account();
        }
        self.selected_account = None;
        self.active_account = None;
        self.app_state = AppState::AccountSelection;
    }

    fn load_active_account(&mut self) -> Result<()> {
        if let Some(manager) = &self.storage_manager {
            self.active_account = manager.load::<GeneralAccountSettings>("general_account")?;
        }
        Ok(())
    }

    pub fn try_unlock_account(&mut self) {
        if self.password_input.is_empty() {
            self.password_error = Some("Password cannot be empty".to_string());
            return;
        }

        if let Some(account_id) = &self.selected_account {
            // Lock any currently open account first
            if let Some(manager) = &mut self.storage_manager {
                manager.lock_account();
            }

            // Initialize storage manager if needed
            if self.storage_manager.is_none() {
                let key_manager = DesktopKeyManager::new(
                    "snailcall".to_string(),
                    FILES_DIR.join("salts"),
                    FILES_DIR.join("snailcall_data"),
                );
                self.storage_manager = Some(StorageManager::new(key_manager));
            }

            // Try to unlock with password
            if let Some(manager) = &mut self.storage_manager {
                match manager.unlock_account_hybrid(
                    account_id,
                    FILES_DIR.join("snailcall_data"),
                    &self.password_input,
                ) {
                    Ok(_) => {
                        self.password_input.clear();
                        if let Err(e) = self.load_active_account() {
                            self.password_error =
                                Some(format!("Failed to load account settings: {}", e));
                            return;
                        }
                        // Success! Clear password and go to main app
                        self.password_error = None;
                        self.app_state = AppState::SnailCall;
                    }
                    Err(e) => {
                        // Show error, clear password
                        self.password_error = Some(format!("Failed to unlock: {}", e));
                        self.password_input.clear();
                    }
                }
            }
        }
    }

    pub fn try_create_account(&mut self) {
        // Create account
        let account_id = format!("account_{}", self.create_account.lginset.account_name);
        info!("Creating account with ID: {}", account_id);

        // Initialize storage manager if needed
        if self.storage_manager.is_none() {
            let key_manager = DesktopKeyManager::new(
                "snailcall".to_string(),
                FILES_DIR.join("salts"),
                FILES_DIR.join("snailcall_data"),
            );
            self.storage_manager = Some(StorageManager::new(key_manager));
        }

        if let Some(manager) = &mut self.storage_manager {
            let password_owned = if self.create_account.lginset.require_password {
                Some(self.create_account.password.clone().unwrap_or_default())
            } else {
                None
            };
            let password = password_owned.as_deref();
            match manager.create_account(&account_id, FILES_DIR.join("snailcall_data"), password) {
                Ok(_) => {
                    if let Some(account) = &mut self.active_account {
                        if let Err(e) = manager.store("general_account", &account) {
                            error!("Failed to store account settings: {}", e);
                            self.create_account_error =
                                Some(format!("Failed to store settings: {}", e));
                            return;
                        }
                    } else {
                        error!("Active account not set after creation");
                        self.create_account_error =
                            Some("Active account not set after creation".to_string());
                        return;
                    }

                    // Success!
                    self.selected_account = Some(account_id.clone());
                    self.create_account.password = None;
                    self.create_account_error = None;
                    self.app_state = AppState::SnailCall;
                    self.available_accounts.push(account_id);
                }
                Err(e) => {
                    self.create_account_error = Some(format!("Failed to create account: {}", e));
                }
            }
        } else {
            error!("Storage manager not initialized");
            self.create_account_error = Some("Storage manager not initialized".to_string());
        }
    }

    pub fn try_update_account(&mut self) {
        if let Some(manager) = &mut self.storage_manager {
            if let Some(account) = &self.active_account {
                match manager.store("general_account", &account) {
                    Ok(_) => {
                        info!("Account updated successfully");
                        self.create_account_error = None;
                    }
                    Err(e) => {
                        error!("Failed to update account: {}", e);
                        self.create_account_error = Some(format!("Update failed: {}", e));
                    }
                }
            }
        }
    }

    pub fn load_accounts(&mut self) {
        self.available_accounts.clear();

        let salts_path = FILES_DIR.join("salts");

        // Create directory if it doesn't exist
        std::fs::create_dir_all(&salts_path).ok();

        // Read all .salt files
        if let Ok(entries) = std::fs::read_dir(&salts_path) {
            for entry in entries.flatten() {
                if let Ok(file_name) = entry.file_name().into_string() {
                    // Extract account_id from filename (remove .salt extension)
                    if file_name.ends_with(".salt") {
                        let account_id = file_name.trim_end_matches(".salt").to_string();
                        self.available_accounts.push(account_id);
                    }
                }
            }
        }

        // Sort for consistent display
        self.available_accounts.sort();
    }
}
