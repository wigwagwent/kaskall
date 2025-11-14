use std::str::FromStr;

use anyhow::{Context, Result};
use kaspa_addresses::Address;
use kaspa_bip32::{
    ExtendedPrivateKey, Language, Mnemonic,
    secp256k1::{self, Secp256k1},
};
use rand::RngCore;
use serde::{Deserialize, Serialize};

use crate::app::SnailCallApp;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WalletInfo {
    pub private_key: secp256k1::SecretKey,
    //pub extended_private_key: ExtendedPrivateKey<secp256k1::SecretKey>,
    //public_key: kaspa_bip32::secp256k1::XOnlyPublicKey,
    pub address: Address,
}

impl Default for WalletInfo {
    fn default() -> Self {
        Self {
            private_key: secp256k1::SecretKey::from_slice(&[0u8; 32])
                .expect("Failed to create default secret key"),
            address: Address::new(
                crate::block::NETWORK_ID.into(),
                kaspa_addresses::Version::PubKey,
                &[0u8; 33],
            ),
        }
    }
}

pub struct ImportWallet {
    pub wallet: Option<WalletInfo>,
}

impl Default for ImportWallet {
    fn default() -> Self {
        Self { wallet: None }
    }
}

impl SnailCallApp {
    pub fn import_wallet_from_mnemonic(&mut self) -> Result<()> {
        let seed_phrase = self
            .seed_words
            .iter()
            .filter(|w| !w.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        let mnemonic = Mnemonic::new(seed_phrase, Language::English)
            .context("Failed to parse mnemonic phrase")?;

        let (x_public_key, private_key) =
            derive_keys_from_mnemonic(mnemonic, self.seed_password.as_deref())
                .context("Failed to derive keys from mnemonic")?;

        let derived_address = Address::new(
            crate::block::NETWORK_ID.into(),
            kaspa_addresses::Version::PubKey,
            &x_public_key.serialize(),
        );

        self.import_wallet.wallet = Some(WalletInfo {
            private_key,
            address: derived_address,
        });

        Ok(())
    }

    pub fn import_wallet_from_priv_key(&mut self) -> Result<()> {
        let secp = Secp256k1::new();

        let secret_key = secp256k1::SecretKey::from_str(&self.private_key_bytes)
            .context("Failed to parse private key - ensure it's a valid hex string")?;

        let public_key = secp256k1::PublicKey::from_secret_key(&secp, &secret_key);
        let x_only_pubkey = public_key.x_only_public_key().0;

        let derived_address = Address::new(
            crate::block::NETWORK_ID.into(),
            kaspa_addresses::Version::PubKey,
            &x_only_pubkey.serialize(),
        );

        self.import_wallet.wallet = Some(WalletInfo {
            private_key: secret_key,
            address: derived_address,
        });

        Ok(())
    }

    pub fn create_wallet(&mut self) -> Result<()> {
        // Generate entropy using thread RNG TODO: use cryptographic RNG
        let mut rng = rand::rng();
        let mut entropy = [0u8; 32];
        rng.fill_bytes(&mut entropy);

        let mnemonic = Mnemonic::from_entropy(entropy.to_vec(), Language::English)
            .context("Failed to create mnemonic from entropy")?;

        let (x_public_key, private_key) =
            derive_keys_from_mnemonic(mnemonic.clone(), self.seed_password.as_deref())
                .context("Failed to derive keys for new wallet")?;

        let derived_address = Address::new(
            crate::block::NETWORK_ID.into(),
            kaspa_addresses::Version::PubKey,
            &x_public_key.serialize(),
        );

        let words: Vec<String> = mnemonic
            .phrase()
            .split_whitespace()
            .map(|s| s.to_string())
            .collect();

        // Fill the array
        for (i, word) in words.iter().enumerate() {
            if i < 24 {
                self.seed_words[i] = word.clone();
            }
        }
        // Clear any remaining boxes
        for i in words.len()..24 {
            self.seed_words[i].clear();
        }

        self.import_wallet.wallet = Some(WalletInfo {
            private_key,
            address: derived_address,
        });

        Ok(())
    }
}

fn derive_keys_from_mnemonic(
    mnemonic: Mnemonic,
    passphrase: Option<&str>,
) -> Result<(secp256k1::XOnlyPublicKey, secp256k1::SecretKey)> {
    let secp = Secp256k1::new();
    let seed = mnemonic.to_seed(passphrase.unwrap_or_default());

    let xprv: ExtendedPrivateKey<secp256k1::SecretKey> =
        ExtendedPrivateKey::<kaspa_bip32::SecretKey>::new(seed)
            .context("Failed to create extended private key from seed")?;

    let path = "m/44'/111111'/0'/0"
        .parse()
        .context("Failed to parse derivation path")?;

    let account_key = xprv
        .derive_path(&path)
        .context("Failed to derive account key from path")?;

    let private_key = account_key
        .derive_child(0.into())
        .context("Failed to derive child key at index 0")?;

    let secret_key = secp256k1::SecretKey::from_slice(&private_key.to_bytes())
        .context("Failed to convert private key to SecretKey")?;

    let public_key = secp256k1::PublicKey::from_secret_key(&secp, &secret_key);
    let x_only_pubkey = public_key.x_only_public_key().0;

    Ok((x_only_pubkey, secret_key))
}
