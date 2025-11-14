use std::{
    collections::{HashMap, HashSet},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use kasia_interface::{AudioPacket, KaspaMessage};
use kaspa_consensus_core::Hash;
use kaspa_wrpc_client::prelude::Notification;
use rodio::buffer::SamplesBuffer;
use tokio::time::sleep;

use crate::{
    BYTES_RECV, END_CALL, FRAME_SIZE, GAS_COST, LATENCY_SUM, PACKETS_RECV, RECENT_PACKETS_FEC,
    RECENT_PACKETS_LOST, SAMPLE_RATE, TOTAL_PACKETS_FEC, TOTAL_PACKETS_LOST, TOTAL_PACKETS_RECV,
    app::features::blockchain::WalletInfo, block::NETWORK_DAA_SCORE,
};

pub async fn recv_task(wallet: WalletInfo, receive_alias: String) {
    let stream = rodio::stream::OutputStreamBuilder::open_default_stream().unwrap();
    let mixer = stream.mixer();
    let sink = rodio::Sink::connect_new(&mixer);
    sink.set_volume(1.0);

    let mut decoder = opus::Decoder::new(SAMPLE_RATE, opus::Channels::Mono).unwrap();

    let (notification_sender, receiver) = async_channel::unbounded::<Notification>();
    let _client =
        kbe_kas_client::connect_kaspa_client(Some(notification_sender), false, true, true)
            .await
            .unwrap();

    println!("Receiving audio at {}Hz...\n", SAMPLE_RATE);

    let target_daa_latency: u64 = 30;

    let mut next_seq: u16 = 0;
    let mut max_seq: u16 = 0;
    let mut playback_started = false;

    let mut buffer: HashMap<u16, (Vec<u8>, u64)> = HashMap::new();

    let mut process_timer = tokio::time::interval(Duration::from_millis(1));
    process_timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

    let mut seen_txid: HashSet<Hash> = HashSet::new();

    loop {
        tokio::select! {
            Ok(notification) = receiver.recv() => {
                match &notification {
                    Notification::VirtualDaaScoreChanged(msg) => {
                        update_if_higher(&NETWORK_DAA_SCORE, msg.virtual_daa_score);
                    }
                    Notification::BlockAdded(msg) => {
                        let current_daa = NETWORK_DAA_SCORE.load(Ordering::SeqCst);
                        for tx in msg.block.transactions.iter() {
                            let tx_id = match tx.verbose_data.as_ref().map(|vd| vd.transaction_id) {
                                Some(id) => id,
                                None => continue,
                            };

                            let compute_mass = match tx.verbose_data.as_ref().map(|vd| vd.compute_mass) {
                                Some(mass) => mass,
                                None => continue,
                            };

                            if seen_txid.contains(&tx_id) {
                                continue;
                            }


                            if tx.payload.starts_with(kasia_interface::CIPH_MSG_PREFIX) {
                                seen_txid.insert(tx_id);
                                if let Some(audio_packet) = decode_packet(&tx.payload, &wallet, &receive_alias) {
                                    let pkt_len = tx.payload.len() as u64;
                                    BYTES_RECV.fetch_add(pkt_len, Ordering::Relaxed);
                                    PACKETS_RECV.fetch_add(1, Ordering::Relaxed);
                                    TOTAL_PACKETS_RECV.fetch_add(1, Ordering::Relaxed);
                                    GAS_COST.fetch_add(compute_mass, Ordering::Relaxed);
                                    // we should not store if the packet is too late
                                    buffer.insert(audio_packet.seq, (audio_packet.data, audio_packet.sent_daa));


                                    let Some(latency) = current_daa.checked_sub(audio_packet.sent_daa) else {
                                        continue; // Skip on overflow
                                    };
                                    LATENCY_SUM.fetch_add(latency, Ordering::Relaxed);


                                    if audio_packet.seq.wrapping_sub(max_seq) < (u16::MAX / 2) {
                                        max_seq = audio_packet.seq;
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }

            _ = process_timer.tick() => {
                if !playback_started {
                    let current_daa = NETWORK_DAA_SCORE.load(Ordering::SeqCst);
                    if current_daa == 0 {
                        continue;
                    }

                    if let Some((_, sent_daa)) = buffer.get(&0) {
                        if current_daa >= sent_daa + target_daa_latency {
                            playback_started = true;
                        }
                    }
                    continue;
                }

                if END_CALL.load(Ordering::Relaxed) {
                    println!("Ending receiver task...");
                    break;
                }

                match buffer.remove(&next_seq) {
                    Some((audio, _daa)) => {
                        // println!("▶️ Playing packet seq={}", next_seq);
                        let decoded_frame = decode_opus_frame(&mut decoder, &audio, next_seq);
                        sink.append(decoded_frame);
                        next_seq = next_seq.wrapping_add(1);
                    }
                    None => {
                        if sink.len() > 1 {
                            continue;
                        }
                        println!("⚠️  Missing packet seq={}, applying FEC/PLC", next_seq);
                        sleep(Duration::from_millis(20)).await;
                        let next_frame_data = buffer.get(&next_seq.wrapping_add(1)).map(|(audio, _)| audio.as_slice());
                        sink.append(apply_fec(&mut decoder, next_frame_data, next_seq));
                        next_seq = next_seq.wrapping_add(1);
                    }
                }
            }
        }
    }
    sink.sleep_until_end();
}

fn decode_packet(packet: &[u8], wallet: &WalletInfo, receive_alias: &str) -> Option<AudioPacket> {
    let msg = KaspaMessage::try_from(packet).unwrap();

    if msg.get_alias() != Some(receive_alias) {
        return None;
    }

    let dec = match msg.decrypt(&wallet.private_key) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Message decryption error happened, {}", e);
            return None;
        }
    };

    if let kasia_interface::KaspaMessage::DecryptPhoneCall { decrypted_msg, .. } = dec {
        Some(decrypted_msg)
    } else {
        println!("✗ Unexpected message type");
        None
    }
}

fn update_if_higher(atom: &AtomicU64, new_score: u64) -> u64 {
    atom.fetch_max(new_score, Ordering::SeqCst).max(new_score)
}

fn decode_opus_frame(decoder: &mut opus::Decoder, data: &[u8], seq: u16) -> SamplesBuffer {
    let mut decoded = vec![0i16; FRAME_SIZE];
    match decoder.decode(data, &mut decoded, false) {
        Ok(size) => {
            let frame_f32: Vec<f32> = decoded[..size]
                .iter()
                .map(|&s| (s as f32 / 32768.0).clamp(-1.0, 1.0))
                .collect();
            let src = SamplesBuffer::new(1, SAMPLE_RATE, frame_f32);
            src
        }
        Err(e) => {
            println!("✗ Decode error for packet {}: {:?}", seq, e);
            get_silence_frame()
        }
    }
}

fn apply_fec(
    decoder: &mut opus::Decoder,
    next_frame_data: Option<&[u8]>,
    seq: u16,
) -> SamplesBuffer {
    let data = match next_frame_data {
        Some(d) => d,
        None => return apply_plc(decoder, seq),
    };

    let mut decoded = vec![0i16; FRAME_SIZE];
    match decoder.decode(data, &mut decoded, true) {
        Ok(size) => {
            let frame_f32: Vec<f32> = decoded[..size]
                .iter()
                .map(|&s| (s as f32 / 32768.0).clamp(-1.0, 1.0))
                .collect();
            TOTAL_PACKETS_FEC.fetch_add(1, Ordering::Relaxed);
            RECENT_PACKETS_FEC.fetch_add(1, Ordering::Relaxed);
            SamplesBuffer::new(1, SAMPLE_RATE, frame_f32)
        }
        Err(e) => {
            eprintln!("✗ FEC decode error for packet {}: {:?}", seq, e);
            apply_plc(decoder, seq)
        }
    }
}

fn apply_plc(decoder: &mut opus::Decoder, seq: u16) -> SamplesBuffer {
    // Packet-loss concealment
    let mut decoded = vec![0i16; FRAME_SIZE];
    match decoder.decode(&[], &mut decoded, false) {
        Ok(size) => {
            let frame_f32: Vec<f32> = decoded[..size]
                .iter()
                .map(|&s| (s as f32 / 32768.0).clamp(-1.0, 1.0))
                .collect();

            // update metrics counters instead of printing
            TOTAL_PACKETS_LOST.fetch_add(1, Ordering::Relaxed);
            RECENT_PACKETS_LOST.fetch_add(1, Ordering::Relaxed);
            let src = SamplesBuffer::new(1, SAMPLE_RATE, frame_f32);
            src
        }
        Err(e) => {
            println!("✗ PLC failed for packet {}: {:?}", seq, e);
            get_silence_frame()
        }
    }
}

fn get_silence_frame() -> SamplesBuffer {
    let silence = vec![0.0f32; FRAME_SIZE];
    SamplesBuffer::new(1, SAMPLE_RATE, silence)
}
