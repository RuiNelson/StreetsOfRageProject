use serde::Serialize;

use crate::system;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    platform: &'static str,
    package_manager: &'static str,
}

/// Open a web page in the user's browser. From an AppImage, the system's `xdg-open` with the
/// system's environment (`system::command`): the opener plugin's would start the browser with the
/// bundle's `LD_LIBRARY_PATH` (GitHub issue 14). Elsewhere, the opener plugin.
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err(format!("not a web page: {url}"));
    }
    if system::appimage_directory().is_some() {
        let program = system::find_program("xdg-open").ok_or("xdg-open was not found")?;
        let mut child = system::command(&program)
            .arg(&url)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|e| format!("could not start xdg-open: {e}"))?;
        std::thread::spawn(move || child.wait());
        return Ok(());
    }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// The last step's Finish: end the wizard.
#[tauri::command]
pub fn finish(app: tauri::AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn platform_info() -> PlatformInfo {
    if cfg!(target_os = "windows") {
        PlatformInfo { platform: "windows", package_manager: "winget" }
    } else if cfg!(target_os = "macos") {
        PlatformInfo { platform: "macos", package_manager: "brew" }
    } else {
        PlatformInfo { platform: "linux", package_manager: "apt" }
    }
}
