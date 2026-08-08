#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod cmd;
mod helper;

use crate::cmd::*;
use crate::helper::start_monitor_watcher;
use std::collections::HashMap;
use std::process::{exit, Child};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Manager, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            start_monitor_watcher(app.handle().clone());
            app.manage(Mutex::new(HashMap::<String, Child>::new()));
            app.manage(Mutex::new(false));
            let quit_i = MenuItem::with_id(app, "quit", "quit", true, None::<&str>)?;
            let show_i = MenuItem::with_id(app, "show", "show", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_i, &quit_i])?;

            TrayIconBuilder::new()
                .menu(&menu)
                .icon(app.default_window_icon().unwrap().clone())
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        let state = app.state::<Mutex<HashMap<String, Child>>>();
                        let mut map = state.lock().unwrap();
                        for v in map.values_mut() {
                            v.kill().unwrap();
                        }
                        exit(0);
                    }
                    "show" => {
                        if app.get_webview_window("main") == None {
                            WebviewWindowBuilder::new(
                                app,
                                "main",
                                tauri::WebviewUrl::App("index.html".into()),
                            )
                            .title("wallpaper engine gui")
                            .inner_size(1200.0, 900.0)
                            .build()
                            .unwrap();
                            let state = app.state::<Mutex<bool>>();
                            *state.lock().unwrap() = true;
                        }
                    }
                    _ => {
                        panic!("Unsupported menu option")
                    }
                })
                .build(app)?;
            Ok(())
        })
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_fs::init())
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                window.destroy().unwrap();
                api.prevent_close();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            get_monitors,
            set_wallpaper_cmd,
            check_new_window,
            apply_saved_wallpapers
        ])
        .build(tauri::generate_context!())?
        .run(|_, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                api.prevent_exit();
            }
        });
    Ok(())
}
