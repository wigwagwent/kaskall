use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use kasia_interface::{AudioPacket, KaspaMessage};
use kaspa_addresses::Address;
use kaspa_consensus_client::UtxoEntryReference;
use kaspa_consensus_core::Hash;
use kaspa_wallet_core::tx::{Generator, GeneratorSettings, PaymentDestination, PaymentOutputs};
use kaspa_wrpc_client::KaspaRpcClient;
use log::{debug, error, info, warn};
use tokio::time::sleep;

use crate::{
    BITRATE, FRAME_SIZE, RNNOISE_FRAME_SIZE, SAMPLE_RATE,
    app::features::blockchain::WalletInfo,
    block::{NETWORK_DAA_SCORE, NETWORK_ID, UtxoRing},
};

pub fn denoise_frame(frame: &[i16], denoiser: &mut nnnoiseless::DenoiseState<'_>) -> Vec<i16> {
    assert_eq!(frame.len(), RNNOISE_FRAME_SIZE);

    let mut input_frame = [0.0f32; RNNOISE_FRAME_SIZE];
    let mut output_frame = [0.0f32; RNNOISE_FRAME_SIZE];

    for (i, &sample) in frame.iter().enumerate() {
        input_frame[i] = sample as f32;
    }

    denoiser.process_frame(&mut output_frame[..], &input_frame[..]);

    output_frame
        .iter()
        .map(|&s| s.clamp(-32768.0, 32767.0) as i16)
        .collect()
}

pub async fn send_task(
    rx: async_channel::Receiver<Vec<i16>>,
    sender: WalletInfo,
    recipient: Address,
    send_alias: String,
) {
    let client = kbe_kas_client::connect_kaspa_client(None, false, false, false)
        .await
        .unwrap();

    let ring = Arc::new(UtxoRing::new());

    sleep(Duration::from_millis(500)).await;
    ring.update(client.clone(), sender.address.clone())
        .await
        .unwrap();

    debug!("Sender task started, address: {}", sender.address);

    let mut encoder =
        opus::Encoder::new(SAMPLE_RATE, opus::Channels::Mono, opus::Application::Voip).unwrap();

    encoder.set_bitrate(opus::Bitrate::Bits(BITRATE)).unwrap();
    encoder.set_packet_loss_perc(50).unwrap();
    encoder.set_inband_fec(true).unwrap();

    info!("Encoder configured: {}Hz, {}bps", SAMPLE_RATE, BITRATE);

    let mut denoiser = nnnoiseless::DenoiseState::new();
    debug!("Noise reduction initialized\n");

    let mut utxo_interval = tokio::time::interval(Duration::from_millis(500));
    utxo_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let mut seq: u16 = 0;

    loop {
        tokio::select! {
            _ = utxo_interval.tick() => {
                if ring.buffer_len().await < 30 {
                    let ring_clone = Arc::clone(&ring);
                    let client_clone = client.clone();
                    let sender_addr = sender.address.clone();
                    tokio::spawn(async move {
                        let _ = ring_clone.update(client_clone, sender_addr).await;
                    });
                }
            }
            result = rx.recv() => {
                if let Ok(frame) = result {
                    // Denoise
                    let mut denoised = Vec::with_capacity(FRAME_SIZE);
                    for rnnoise_chunk in frame.chunks(RNNOISE_FRAME_SIZE) {
                        if rnnoise_chunk.len() == RNNOISE_FRAME_SIZE {
                            let denoised_chunk = denoise_frame(rnnoise_chunk, &mut denoiser);
                            denoised.extend_from_slice(&denoised_chunk);
                        } else {
                            let mut padded = rnnoise_chunk.to_vec();
                            padded.resize(RNNOISE_FRAME_SIZE, 0);
                            let denoised_chunk = denoise_frame(&padded, &mut denoiser);
                            denoised.extend_from_slice(&denoised_chunk[..rnnoise_chunk.len()]);
                        }
                    }

                    // Encode
                    let mut encoded = vec![0u8; 4000];
                    if let Ok(size) = encoder.encode(&denoised, &mut encoded) {
                        encoded.truncate(size);

                        let utxo = ring.take_next().await.expect("No UTXO available for sending");
                        let client = client.clone();
                        let recipient = recipient.clone();
                        let sender = sender.clone();
                        let send_alias = send_alias.clone();

                        tokio::spawn(async move {
                            send_audio_frame(client, seq, encoded, utxo, recipient, sender, send_alias).await;
                        });

                        seq = seq.wrapping_add(1);
                    }
                } else {
                    warn!("Sender task: channel closed, exiting");
                    break;
                }
            }
        }
    }
}

async fn send_audio_frame(
    client: Arc<KaspaRpcClient>,
    seq: u16,
    encoded: Vec<u8>,
    utxo: UtxoEntryReference,
    recipient: Address,
    sender: WalletInfo,
    send_alias: String,
) {
    let current_daa = NETWORK_DAA_SCORE.load(Ordering::SeqCst);

    let audio_packet = AudioPacket {
        seq,
        sent_daa: current_daa,
        data: encoded,
    };

    let msg = KaspaMessage::new_phonecall(send_alias, audio_packet);
    let enc_msg = msg.encrypt(&recipient.to_string()).unwrap();

    //packet_buffer.push(enc_msg.to_payload().unwrap());
    let tx_result = send_payload_transaction(
        client.clone(),
        vec![utxo],
        Some(enc_msg.to_payload().unwrap()),
        sender,
    )
    .await
    .map_err(|e| e.to_string());

    match tx_result {
        Ok(_) => {}
        Err(e) => {
            error!("⚠️  Failed to send transaction: {}", e);
        }
    }
}

async fn send_payload_transaction(
    client: Arc<KaspaRpcClient>,
    utxos: Vec<UtxoEntryReference>,
    payload: Option<Vec<u8>>,
    sender: WalletInfo,
) -> Result<Hash, Box<dyn std::error::Error>> {
    let outputs = PaymentOutputs {
        outputs: Vec::new(),
    };
    let settings = GeneratorSettings::try_new_with_iterator(
        NETWORK_ID,
        Box::new(utxos.into_iter()),
        None,
        sender.address,
        1,
        1,
        PaymentDestination::PaymentOutputs(outputs),
        None,
        kaspa_wallet_core::tx::Fees::SenderPays(0),
        payload,
        None,
    )?;

    let generator = Generator::try_new(settings, None, None)?;

    let pending = generator
        .generate_transaction()?
        .ok_or("No transaction generated")?;

    pending.try_sign_with_keys(&[sender.private_key.secret_bytes()], None)?;
    let id = pending.try_submit(&client.rpc_api()).await?;
    Ok(id)
}
