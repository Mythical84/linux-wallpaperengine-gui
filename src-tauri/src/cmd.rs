use crate::helper::set_wallpaper;
use display_info::DisplayInfo;
use std::collections::HashMap;
use std::env::home_dir;
use std::fs;
use std::process::{Child, Command};
use std::sync::Mutex;
use tauri::State;

#[tauri::command]
pub fn get_monitors() -> Vec<String> {
    let mut monitors: Vec<String> = Vec::<String>::new();
    let infos = DisplayInfo::all().unwrap();
    for info in infos {
        monitors.push(info.name);
    }

    return monitors;
}

#[tauri::command]
pub fn apply_saved_wallpapers(
    new_window: State<'_, Mutex<bool>>,
    wallpapers: State<'_, Mutex<HashMap<String, Child>>>,
) -> (bool, String) {
    let mut path = home_dir().unwrap();
    path.push(".local/share/wallpaper-engine-gui/saved_wallpapers.json");
    if !path.exists() {
        return (false, String::new());
    }
    let contents = fs::read_to_string(path).unwrap();
    let parsed = json::parse(&contents).unwrap();
    let path = parsed["path"].to_owned().to_string();

    if new_window.lock().unwrap().clone() {
        return (true, path);
    }

    let mut map = wallpapers.lock().unwrap();
    for i in 0..parsed["wallpapers"].len() {
        let mut cmd = Command::new("linux-wallpaperengine");
        cmd.args([
            "--screen-root",
            parsed["wallpapers"][i]["monitor"].as_str().unwrap(),
            "--bg",
            parsed["wallpapers"][i]["id"].as_str().unwrap(),
        ]);
        map.insert(
            parsed["wallpapers"][i]["monitor"]
                .as_str()
                .unwrap()
                .to_owned(),
            cmd.spawn().unwrap(),
        );
    }
    return (true, path);
}

#[tauri::command]
pub fn set_wallpaper_cmd(
    state: State<'_, Mutex<HashMap<String, Child>>>,
    monitor: &str,
    id: &str,
    args: Vec<&str>,
) {
    set_wallpaper(state.inner(), monitor, id, args);
}

#[tauri::command]
pub fn check_new_window(state: State<'_, Mutex<bool>>) -> bool {
    return state.lock().unwrap().clone();
}
