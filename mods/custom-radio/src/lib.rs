pub mod audio;
pub mod config;
pub mod decoder;
pub mod feed;
pub mod game_bridge;
pub mod icons;
pub mod lang;
pub mod native_stations;
mod outputs;
pub mod phone_app;
pub mod phone_screen;
pub mod player_art;
pub mod radio;
pub mod spotify_api;
pub mod spotify_smtc;
pub mod station_icons;
pub mod streams;
pub mod text_names;
pub mod util;
pub mod wheel;
pub mod ytdlp;

use std::sync::Once;

use bbc_runtime::{logging, sdk};

static INIT_ONCE: Once = Once::new();

#[unsafe(no_mangle)]
pub extern "C" fn bbc_mod_init(base: usize, tls_index: u32) {
    INIT_ONCE.call_once(|| {
        logging::to_file("custom-radio.log");
        tracing::info!("Custom Radio {} (base {base:#x}, tls {tls_index})", env!("CARGO_PKG_VERSION"));
        if sdk::init(base, tls_index) {
            radio::install(base);
        } else {
            tracing::warn!("not installed: bbc_mods.dll is missing");
        }
    });
}
