#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod catalog;
mod commands;
mod config;
mod download;
mod files;
mod host;
mod install;
mod keybinds;
mod patches;
mod switches;
mod tools;

use tauri::{Emitter, WindowEvent};

fn main() {
    if tools::is_second() {
        return;
    }
    tools::remove_old_version();
    tauri::Builder::default()
        .manage(commands::App::load())
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(focused) = event {
                let _ = window.emit("focus", focused);
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::catalog,
            commands::status,
            commands::refresh,
            commands::discover,
            commands::pick_folder,
            commands::use_folder,
            commands::set_start,
            commands::set_update_on_start,
            commands::set_switch,
            commands::set_plugin,
            commands::set_key,
            commands::use_key_preset,
            commands::install,
            commands::install_file,
            commands::remove,
            commands::play,
            commands::open_host_launcher,
            commands::pick_game,
            commands::apply_patch,
            commands::undo_patch,
            commands::update_launcher,
            commands::open,
        ])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
