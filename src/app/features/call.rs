use log::{debug, error};
use std::{sync::atomic::Ordering, time::Instant};

use crate::{
    BYTES_RECV, END_CALL, GAS_COST, PACKETS_RECV, RECENT_PACKETS_FEC, RECENT_PACKETS_LOST,
    TOTAL_PACKETS_LOST,
    app::{SnailCallApp, format_with_commas, loader_task},
    receiver::recv_task,
    send_audio::send_task,
};

impl SnailCallApp {
    pub fn start_call(&mut self) {
        let recipient_addr = match &self.recipient_address {
            Some(addr) => addr,
            None => {
                error!("No recipient address specified for the call");
                return;
            }
        };

        let send_alias = match &self.send_alias {
            Some(alias) => alias,
            None => {
                error!("No send alias specified for the call");
                return;
            }
        };

        let receive_alias = match &self.receive_alias {
            Some(alias) => alias,
            None => {
                error!("No receive alias specified for the call");
                return;
            }
        };
        let Some(account) = self.active_account.as_ref() else {
            error!("No wallet available to start the call");
            return;
        };

        END_CALL.store(false, Ordering::Relaxed);
        self.in_call = true;
        self.call_start = Some(Instant::now());

        // Reset recent stats
        RECENT_PACKETS_LOST.store(0, Ordering::Relaxed);
        RECENT_PACKETS_FEC.store(0, Ordering::Relaxed);

        // Create channel
        let (tx, rx) = async_channel::bounded::<Vec<i16>>(100);
        self.tx = Some(tx.clone());

        // Spawn tasks
        let runtime = self.runtime.clone();

        self.loader_handle = Some(runtime.spawn(loader_task(tx)));
        self.sender_handle = Some(runtime.spawn(send_task(
            rx,
            account.wallet_info.clone(),
            recipient_addr.clone(),
            send_alias.clone(),
        )));
        self.receiver_handle = Some(runtime.spawn(recv_task(
            account.wallet_info.clone(),
            receive_alias.clone(),
        )));

        debug!("📞 Call started");
    }

    pub fn end_call(&mut self) {
        END_CALL.store(true, Ordering::Relaxed);

        // Drop the sender to unblock tasks
        self.tx = None;

        // Wait for tasks to complete
        if let Some(handle) = self.loader_handle.take() {
            self.runtime.block_on(async {
                handle.await.ok();
            });
        }
        if let Some(handle) = self.sender_handle.take() {
            self.runtime.block_on(async {
                handle.await.ok();
            });
        }
        if let Some(handle) = self.receiver_handle.take() {
            self.runtime.block_on(async {
                handle.await.ok();
            });
        }

        self.in_call = false;
        debug!("📞 Call ended");
    }

    pub fn update_stats(&mut self) {
        let bytes = BYTES_RECV.load(Ordering::Relaxed) as f64;
        let packets = PACKETS_RECV.load(Ordering::Relaxed) as f64;
        let gas = GAS_COST.load(Ordering::Relaxed);

        if let Some(start) = self.call_start {
            let elapsed = start.elapsed().as_secs_f64();

            if elapsed > 0.0 {
                self.current_kbps = (bytes * 8.0) / 1024.0 / elapsed;
                self.total_kb = bytes / 1024.0;

                // Convert sompi to kaspa (assuming 1 KAS = 100_000_000 sompi)
                self.total_cost = gas as f64 / 100_000_000.0;
                self.cost_per_min = self.total_cost * 60.0 / elapsed;
            }

            if packets > 0.0 {
                let total_lost = TOTAL_PACKETS_LOST.load(Ordering::Relaxed);
                self.loss_pct = (total_lost as f64 / packets) * 100.0;
            }
        }

        // For the global aesthetic counter - simulate network activity
        // In production, this would be a real global counter from your backend
        let base_count = 847_122;
        let variation = (self.last_stats_update.elapsed().as_millis() % 10000) as u64;
        let simulated_global = base_count + variation;
        self.packets_in_flight = format_with_commas(simulated_global);
    }
}
