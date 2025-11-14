use kaspa_addresses::Address;

use crate::app::features::{
    account::{AccountSettings, LoginSettings},
    blockchain::WalletInfo,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct GeneralAccountSettings {
    pub login_settings: LoginSettings,
    pub account_settings: AccountSettings,
    pub wallet_info: WalletInfo,
    pub contacts: Contacts,
}

impl Default for GeneralAccountSettings {
    fn default() -> Self {
        Self {
            account_settings: Default::default(),
            login_settings: Default::default(),
            wallet_info: Default::default(),
            contacts: Default::default(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Contacts {
    pub entries: Vec<ContactEntry>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ContactEntry {
    pub emoji: String,
    pub name: String,
    pub address: Address,
    pub send_alias: String,
    pub receive_alias: String,
}

impl Default for Contacts {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}
