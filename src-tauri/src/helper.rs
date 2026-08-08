use std::collections::HashMap;
use std::process::{Child, Command};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::cmd::{apply_saved_wallpapers, get_monitors};

pub fn start_monitor_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_count = 0;

        loop {
            let monitors = get_monitors();

            if monitors.len() > last_count && last_count > 0 {
                apply_saved_wallpapers(
                    app.state::<Mutex<bool>>(),
                    app.state::<Mutex<HashMap<String, Child>>>(),
                );
            }

            last_count = monitors.len();

            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

pub fn set_wallpaper(
    wallpapers: &Mutex<HashMap<String, Child>>,
    monitor: &str,
    id: &str,
    properties: Vec<&str>,
) {
    let mut map = wallpapers.lock().unwrap();
    if map.contains_key(monitor) {
        map.get_mut(monitor).unwrap().kill().unwrap();
    }
    // let mut cmd = Command::new(format!("sh -c linux-wallpaperengine --screen-root {monitor} --{args} --bg {id}"));
    let mut cmd = Command::new("linux-wallpaperengine");
    let mut args = vec!["--screen-root", monitor, "--bg", id];
    args.append(&mut properties.clone());
    cmd.args(args);
    map.insert(monitor.to_owned(), cmd.spawn().unwrap());
}
