use eframe::egui;
use egui_keyboard::Keyboard;
use kaspa_addresses::Address;
use log::{debug, error, info, warn};
use rodio::cpal::traits::{HostTrait, StreamTrait};
use rodio::{DeviceTrait, cpal};
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use crate::END_CALL;
use crate::app::features::account::CreateAccount;
use crate::app::features::account_settings::GeneralAccountSettings;
use crate::app::features::blockchain::ImportWallet;
use crate::db::desktop::DesktopStorage;
use crate::db::desktop_key::DesktopKeyManager;
use crate::db::high::StorageManager;
use crate::{RECENT_PACKETS_FEC, RECENT_PACKETS_LOST};

#[derive(Debug, Clone, PartialEq)]
pub enum AppState {
    AccountSelection,
    PasswordEntry,
    SnailCall,
    CreateAccount,
    CreateBlockWallet,
    ImportBlockSeed,
    ImportBlockPrivKey,
    ViewCreatedSeed,
    AddContact,
}

pub mod features;
mod pages;

pub struct SnailCallApp {
    runtime: Arc<Runtime>,

    // App navigation
    app_state: AppState,
    selected_account: Option<String>,

    // Password entry
    password_input: String,
    password_error: Option<String>,

    // Storage manager
    storage_manager: Option<StorageManager<DesktopKeyManager, DesktopStorage>>,

    // SnailCall state (existing fields)
    in_call: bool,
    call_start: Option<Instant>,
    loader_handle: Option<JoinHandle<()>>,
    sender_handle: Option<JoinHandle<()>>,
    receiver_handle: Option<JoinHandle<()>>,
    tx: Option<async_channel::Sender<Vec<i16>>>,
    last_stats_update: Instant,
    stats_update_interval: Duration,
    current_kbps: f64,
    total_kb: f64,
    cost_per_min: f64,
    total_cost: f64,
    loss_pct: f64,
    packets_in_flight: String,

    seed_words: [String; 24],
    seed_password: Option<String>,
    private_key_bytes: String,
    create_account_error: Option<String>,
    available_accounts: Vec<String>,

    create_account: CreateAccount,
    recipient_address: Option<Address>,
    send_alias: Option<String>,
    receive_alias: Option<String>,

    import_wallet: ImportWallet,

    keyboard: Keyboard,

    active_account: Option<GeneralAccountSettings>,

    add_contact_emoji_index: usize,
    add_contact_name: String,
    add_contact_address: String,
    add_contact_send_alias: String,
    add_contact_receive_alias: String,
    add_contact_show_errors: bool,
}

impl Default for SnailCallApp {
    fn default() -> Self {
        let mut app = Self {
            runtime: Arc::new(Runtime::new().unwrap()),
            app_state: AppState::AccountSelection, // Start at account selection
            selected_account: None,

            password_error: None,
            password_input: String::new(),
            storage_manager: None,
            in_call: false,
            call_start: None,
            loader_handle: None,
            sender_handle: None,
            receiver_handle: None,
            tx: None,
            last_stats_update: Instant::now(),
            stats_update_interval: Duration::from_millis(500),
            current_kbps: 0.0,
            total_kb: 0.0,
            cost_per_min: 0.0,
            total_cost: 0.0,
            loss_pct: 0.0,
            packets_in_flight: String::from("0"),

            seed_words: [(); 24].map(|_| String::new()),
            seed_password: None,
            private_key_bytes: String::new(),
            create_account_error: None,
            available_accounts: Vec::new(),
            create_account: Default::default(),
            recipient_address: None,
            send_alias: None,
            receive_alias: None,

            import_wallet: Default::default(),

            keyboard: Keyboard::default(),

            active_account: None,

            add_contact_emoji_index: 0,
            add_contact_name: String::new(),
            add_contact_address: String::new(),
            add_contact_send_alias: String::new(),
            add_contact_receive_alias: String::new(),
            add_contact_show_errors: false,
        };

        app.load_accounts();
        app
    }
}

impl SnailCallApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    let len = s.len();

    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (len - i) % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }

    result
}

impl eframe::App for SnailCallApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Update stats periodically (only when in SnailCall state)
        if self.app_state == AppState::SnailCall
            && self.last_stats_update.elapsed() >= self.stats_update_interval
        {
            if self.in_call {
                self.update_stats();

                // Reset recent counters every 5 seconds
                if self.last_stats_update.elapsed() >= Duration::from_secs(5) {
                    RECENT_PACKETS_LOST.store(0, Ordering::Relaxed);
                    RECENT_PACKETS_FEC.store(0, Ordering::Relaxed);
                }
            }
            self.last_stats_update = Instant::now();
        }

        // Request continuous repainting when in call
        if self.in_call {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            self.keyboard.pump_events(ctx);

            #[cfg(target_os = "android")]
            // This is for the top bar of at least my phone
            ui.add_space(40.0);

            // Route to the appropriate page based on app state
            match self.app_state {
                AppState::AccountSelection => self.render_account_selection(ui),
                AppState::PasswordEntry => self.render_password_entry(ui),
                AppState::SnailCall => self.render_snail_call(ui),
                AppState::CreateAccount => self.render_create_account(ui),
                AppState::CreateBlockWallet => self.render_create_block_wallet(ui),
                AppState::ImportBlockSeed => self.render_import_block_seed(ui),
                AppState::ImportBlockPrivKey => self.render_import_block_priv_key(ui),
                AppState::ViewCreatedSeed => self.render_view_created_seed(ui),
                AppState::AddContact => self.render_add_contact(ui),
            }
        });
    }
}

async fn loader_task(tx: async_channel::Sender<Vec<i16>>) {
    let host = cpal::default_host();

    let device = match host.default_input_device() {
        Some(dev) => dev,
        None => {
            error!("No input device available");
            END_CALL.store(true, Ordering::Relaxed);
            return;
        }
    };

    let device_name = device.name().unwrap_or_else(|_| "Unknown".to_string());
    debug!("Using microphone: {}", device_name);

    let config = match device.supported_input_configs() {
        Ok(configs) => {
            let mut found_config = None;

            for config in configs {
                if config.channels() == 1
                    && config.min_sample_rate() <= cpal::SampleRate(48000)
                    && config.max_sample_rate() >= cpal::SampleRate(48000)
                {
                    found_config = Some(config.with_sample_rate(cpal::SampleRate(48000)));
                    debug!("Found 48kHz mono config");
                    break;
                }
            }

            found_config.unwrap_or_else(|| {
                warn!("No mono config found, will convert stereo to mono");
                device.default_input_config().unwrap()
            })
        }
        Err(_) => {
            warn!("Could not enumerate configs, using default");
            device.default_input_config().unwrap()
        }
    };

    let input_sample_rate = config.sample_rate().0;
    let input_channels = config.channels() as usize;

    debug!(
        "Microphone config: {}Hz, {} channel(s)",
        input_sample_rate, input_channels
    );

    const TARGET_SAMPLE_RATE: u32 = 48000;
    const FRAME_MS: u64 = 60;

    // Input frame size: 60ms at the INPUT sample rate
    let input_frame_size = (input_sample_rate as usize * FRAME_MS as usize) / 1000;

    // Output frame size: 60ms at 48kHz
    let output_frame_size = (TARGET_SAMPLE_RATE as usize * FRAME_MS as usize) / 1000; // 2880

    debug!(
        "Frame sizes - Input: {} samples at {}Hz, Output: {} samples at {}Hz",
        input_frame_size, input_sample_rate, output_frame_size, TARGET_SAMPLE_RATE
    );

    // Create resampler with 60ms input chunks
    let needs_resampling = input_sample_rate != TARGET_SAMPLE_RATE;
    let resampler = if needs_resampling {
        info!(
            "Resampling enabled: {}Hz -> {}Hz",
            input_sample_rate, TARGET_SAMPLE_RATE
        );

        let params = SincInterpolationParameters {
            sinc_len: 256,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 256,
            window: WindowFunction::BlackmanHarris2,
        };

        Some(
            SincFixedIn::<f32>::new(
                TARGET_SAMPLE_RATE as f64 / input_sample_rate as f64,
                2.0,
                params,
                input_frame_size, // Use 60ms input chunk size directly
                1,                // mono
            )
            .expect("Failed to create resampler"),
        )
    } else {
        debug!("No resampling needed");
        None
    };

    let frame_buffer: Arc<Mutex<Vec<i16>>> =
        Arc::new(Mutex::new(Vec::with_capacity(input_frame_size)));
    let frame_buffer_clone = frame_buffer.clone();
    let tx_clone = tx.clone();
    let resampler = Arc::new(Mutex::new(resampler));
    let resampler_clone = resampler.clone();

    let stream = match device.build_input_stream(
        &config.into(),
        move |data: &[f32], _: &_| {
            if END_CALL.load(Ordering::Relaxed) {
                return;
            }

            // Convert to mono i16 samples
            let mono_samples: Vec<i16> = if input_channels == 1 {
                data.iter()
                    .map(|&s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                    .collect()
            } else {
                data.chunks(input_channels)
                    .map(|frame| {
                        let sum: f32 = frame.iter().sum();
                        let avg = sum / input_channels as f32;
                        (avg.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                    })
                    .collect()
            };

            if let Ok(mut buffer) = frame_buffer_clone.lock() {
                buffer.extend_from_slice(&mono_samples);

                // Process complete 60ms input frames
                while buffer.len() >= input_frame_size {
                    let input_frame: Vec<i16> = buffer.drain(..input_frame_size).collect();

                    let output_frame = if let Ok(mut resampler_opt) = resampler_clone.lock() {
                        if let Some(ref mut resampler) = *resampler_opt {
                            // Convert to f32 for resampling
                            let samples_f32: Vec<f32> = input_frame
                                .iter()
                                .map(|&s| s as f32 / i16::MAX as f32)
                                .collect();

                            let waves_in = vec![samples_f32];
                            match resampler.process(&waves_in, None) {
                                Ok(waves_out) => {
                                    // Convert back to i16
                                    waves_out[0]
                                        .iter()
                                        .map(|&s| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
                                        .collect()
                                }
                                Err(e) => {
                                    error!("Resampling error: {}", e);
                                    continue;
                                }
                            }
                        } else {
                            // No resampling needed
                            input_frame
                        }
                    } else {
                        input_frame
                    };

                    if tx_clone.try_send(output_frame).is_err() {
                        debug!("Dropped frame - channel full or closed");
                    }
                }
            }
        },
        |err| {
            error!("Stream error: {}", err);
            END_CALL.store(true, Ordering::Relaxed);
        },
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            error!("Failed to build input stream: {}", e);
            END_CALL.store(true, Ordering::Relaxed);
            return;
        }
    };

    if let Err(e) = stream.play() {
        error!("Failed to start stream: {}", e);
        END_CALL.store(true, Ordering::Relaxed);
        return;
    }

    debug!(
        "🎤 Microphone streaming started ({}ms mono chunks at {}Hz)",
        FRAME_MS, TARGET_SAMPLE_RATE
    );

    while !END_CALL.load(Ordering::Relaxed) {
        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    drop(stream);
    debug!("🎤 Microphone stream stopped");
}
