use std::{
    path::PathBuf,
    sync::{
        LazyLock,
        atomic::{AtomicBool, AtomicU64},
    },
};

pub mod app;
pub mod block;
pub mod db;
pub mod receiver;
pub mod send_audio;

pub const SAMPLE_RATE: u32 = 48_000;
pub const BITRATE: i32 = 12_000;
pub const FRAME_MS: u32 = 60;
pub const FRAME_SIZE: usize = ((SAMPLE_RATE * FRAME_MS) / 1000) as usize;
pub const RNNOISE_FRAME_SIZE: usize = 480;

pub static END_CALL: AtomicBool = AtomicBool::new(false);

// Stats for receiver
pub static BYTES_RECV: AtomicU64 = AtomicU64::new(0);
pub static PACKETS_RECV: AtomicU64 = AtomicU64::new(0);
pub static TOTAL_PACKETS_RECV: AtomicU64 = AtomicU64::new(0);
pub static GAS_COST: AtomicU64 = AtomicU64::new(0);
pub static TOTAL_PACKETS_LOST: AtomicU64 = AtomicU64::new(0);
pub static RECENT_PACKETS_LOST: AtomicU64 = AtomicU64::new(0);
pub static TOTAL_PACKETS_FEC: AtomicU64 = AtomicU64::new(0);
pub static RECENT_PACKETS_FEC: AtomicU64 = AtomicU64::new(0);
pub static LATENCY_SUM: AtomicU64 = AtomicU64::new(0);

#[cfg(target_os = "android")]
use std::sync::OnceLock;

#[cfg(target_os = "android")]
static ANDROID_APP: OnceLock<winit::platform::android::activity::AndroidApp> = OnceLock::new();

#[cfg(target_os = "android")]
#[allow(dead_code)]
static CACHE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let data_path = ANDROID_APP
        .get()
        .expect("AndroidApp not initialized")
        .internal_data_path()
        .expect("Failed to get internal data path for cache");

    // Go up one level and enter 'cache' directory
    data_path.parent().unwrap().join("cache")
});

#[cfg(target_os = "android")]
static FILES_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    ANDROID_APP
        .get()
        .expect("AndroidApp not initialized")
        .internal_data_path()
        .expect("Failed to get internal data path")
});

#[cfg(not(target_os = "android"))]
#[allow(dead_code)]
static CACHE_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let dir = PathBuf::from("./cache");
    std::fs::create_dir_all(&dir).unwrap();
    dir
});

#[cfg(not(target_os = "android"))]
static FILES_DIR: LazyLock<PathBuf> = LazyLock::new(|| {
    let dir = PathBuf::from("./data");
    std::fs::create_dir_all(&dir).unwrap();
    dir
});
// Initialize function for shared setup
#[cfg(target_os = "android")]
// Android entry point
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    ANDROID_APP.set(app.clone()).ok();
    use eframe::egui;

    // Initialize Android logging
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("SnailCall"),
    );

    let options = eframe::NativeOptions {
        android_app: Some(app),
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([360.0, 640.0])
            .with_resizable(true),
        ..Default::default()
    };

    let _ = eframe::run_native(
        "🐌 SnailCall",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_pixels_per_point(1.0);
            Ok(Box::new(app::SnailCallApp::new(cc)))
        }),
    );
}
