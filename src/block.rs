use std::{
    collections::{HashSet, VecDeque},
    sync::{Arc, atomic::AtomicU64},
};

use kaspa_addresses::Address;
use kaspa_consensus_client::{TransactionOutpoint, UtxoEntryReference};
use kaspa_consensus_core::Hash;
use kaspa_wrpc_client::KaspaRpcClient;
use kaspa_wrpc_client::prelude::RpcApi;
use kaspa_wrpc_client::prelude::{NetworkId, NetworkType};
use tokio::sync::Mutex;

pub const NETWORK_ID: NetworkId = NetworkId::new(NetworkType::Mainnet);
pub static NETWORK_DAA_SCORE: AtomicU64 = AtomicU64::new(0);

type OutpointKey = (Hash, u32); // (txid, index)

fn key_from_outpoint(op: &TransactionOutpoint) -> OutpointKey {
    (op.transaction_id(), op.index())
}

pub struct UtxoRing {
    buffer: Arc<Mutex<VecDeque<UtxoEntryReference>>>,
    spent: Arc<Mutex<HashSet<OutpointKey>>>,
}

impl UtxoRing {
    pub fn new() -> Self {
        UtxoRing {
            buffer: Arc::new(Mutex::new(VecDeque::new())),
            spent: Arc::new(Mutex::new(HashSet::new())),
        }
    }

    pub async fn take_next(&self) -> Option<UtxoEntryReference> {
        let mut buffer = self.buffer.lock().await;
        let mut spent = self.spent.lock().await;
        let utxo = buffer.pop_front()?;
        let key = key_from_outpoint(&utxo.utxo.outpoint);
        spent.insert(key);
        Some(utxo)
    }

    pub async fn buffer_len(&self) -> usize {
        self.buffer.lock().await.len()
    }

    pub async fn update(
        &self,
        client: Arc<KaspaRpcClient>,
        address: Address,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Fetch UTXOs WITHOUT holding any locks
        let utxos = client.get_utxos_by_addresses(vec![address]).await?;

        // Only lock when modifying the collections
        let mut buffer = self.buffer.lock().await;
        let spent = self.spent.lock().await;

        let existing_keys: HashSet<OutpointKey> = buffer
            .iter()
            .map(|u| key_from_outpoint(&u.utxo.outpoint))
            .collect();

        for utxo in utxos {
            let entry = UtxoEntryReference::from(utxo);
            let k = key_from_outpoint(&entry.utxo.outpoint);
            if !existing_keys.contains(&k) && !spent.contains(&k) {
                buffer.push_back(entry);
            }
        }

        Ok(())
    }
}
