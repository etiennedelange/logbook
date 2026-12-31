//! What the app does to the outside world: open a terminal to resume a session, open folders and links,
//! remember the theme and zoom, and read `latest.json`. The same behaviour as `src-tauri/src/commands.rs`.

use logbook_core::source::Resume;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Opens a new terminal in the session's working folder running the agent's resume command.
#[cfg(windows)]
pub fn launch_terminal(resume: &Resume) -> std::io::Result<()> {
    use logbook_app::model::agents::wt_escape;
    use std::process::Command;
    let dir = resume
        .cwd
        .clone()
        .filter(|c| Path::new(c).is_dir())
        .unwrap_or_else(|| std::env::var("USERPROFILE").unwrap_or_else(|_| ".".into()));
    // Passed as separate arguments, never as one shell string.
    let command = std::iter::once(resume.program.as_str()).chain(resume.args.iter().map(String::as_str));

    // Windows Terminal when installed, otherwise a plain console window.
    let wt = Command::new("wt.exe").args(["-d", &wt_escape(&dir), "cmd", "/k"]).args(command.clone()).spawn();
    if wt.is_ok() {
        return Ok(());
    }
    Command::new("cmd").args(["/c", "start", "", "cmd", "/k"]).args(command).current_dir(&dir).spawn().map(|_| ())
}

#[cfg(not(windows))]
pub fn launch_terminal(_resume: &Resume) -> std::io::Result<()> {
    Err(std::io::Error::other("opening a terminal is only supported on Windows; copy the command instead"))
}

/// Opens a folder in the file manager.
pub fn open_folder(path: &str) -> Result<(), String> {
    if !Path::new(path).is_dir() {
        return Err(format!("{path} no longer exists"));
    }
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(program).arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// The licences of everything built into the app (`pnpm notices`). In the exe itself, so every copy carries them.
pub const THIRD_PARTY_NOTICES: &str = include_str!("../THIRD_PARTY_NOTICES.txt");

/// Writes the licences next to the index, for the system's text viewer to open.
pub fn write_notices() -> Result<PathBuf, String> {
    let path = logbook_core::paths::index_cache_path().with_file_name("third-party-notices.txt");
    std::fs::write(&path, THIRD_PARTY_NOTICES).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
    Ok(path)
}

/// Web links only: a transcript's text can hold anything.
pub fn check_link(url: &str) -> Result<(), String> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(())
    } else {
        Err(format!("only web links can be opened: {url}"))
    }
}

/// Where the window was, for the next start.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
pub struct SavedWindow {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub maximized: bool,
}

/// The notes of an update that is being installed, kept so the new version can show them once.
#[derive(Serialize, Deserialize, Clone, PartialEq)]
pub struct SavedNotes {
    pub version: String,
    pub notes: Option<String>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Settings {
    /// `None`: no choice yet, so the system's.
    pub dark: Option<bool>,
    pub zoom: Option<f32>,
    pub window: Option<SavedWindow>,
    pub whats_new: Option<SavedNotes>,
}

fn settings_path() -> PathBuf {
    let base = std::env::var_os("LOGBOOK_CACHE_DIR")
        .map(PathBuf::from)
        .or_else(|| dirs::data_local_dir().map(|d| d.join("Logbook")));
    base.unwrap_or_else(|| PathBuf::from(".")).join("gpui-settings.json")
}

pub fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    let path = settings_path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    if let Ok(json) = serde_json::to_string(s) {
        std::fs::write(path, json).ok();
    }
}

pub const ZOOM_MIN: f32 = 0.5;
pub const ZOOM_MAX: f32 = 2.0;

pub fn clamp_zoom(z: f32) -> f32 {
    if z.is_finite() {
        z.clamp(ZOOM_MIN, ZOOM_MAX)
    } else {
        1.0
    }
}

/// Exponential step: one mouse-wheel notch (|delta| = 100) is about 10%.
pub fn next_zoom(current: f32, delta_y: f32) -> f32 {
    clamp_zoom(current * (-delta_y / 1000.0).exp())
}

/// Only one Logbook at a time: a second start brings the first one forward and returns `false`.
#[cfg(windows)]
pub fn claim_single_instance() -> bool {
    use windows_sys::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let name = wide("Local\\dev.etienne.logbook");
    // SAFETY: plain Win32 calls with NUL-terminated strings that outlive them. The mutex handle is kept
    // open for the life of the process on purpose: that is what holds the claim.
    unsafe {
        let mutex = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if mutex.is_null() || GetLastError() != ERROR_ALREADY_EXISTS {
            return true;
        }
        let title = wide("Logbook");
        let window = FindWindowW(std::ptr::null(), title.as_ptr());
        if !window.is_null() {
            if IsIconic(window) != 0 {
                ShowWindow(window, SW_RESTORE);
            }
            SetForegroundWindow(window);
        }
        false
    }
}

#[cfg(not(windows))]
pub fn claim_single_instance() -> bool {
    true
}

/// The largest installer this will download: a runaway response shouldn't fill the disk.
const MAX_INSTALLER_BYTES: u64 = 400 * 1024 * 1024;

/// Downloads an installer into memory (it is checked against its signature before it touches the disk).
pub fn download(url: &str) -> Result<Vec<u8>, String> {
    let mut resp = ureq::get(url).call().map_err(|e| format!("Couldn't download the update: {e}"))?;
    resp.body_mut()
        .with_config()
        .limit(MAX_INSTALLER_BYTES)
        .read_to_vec()
        .map_err(|e| format!("Couldn't download the update: {e}"))
}

/// Runs a verified installer the way Tauri's updater did: passive (a progress bar, no questions), as an
/// update, and restarting Logbook when it's done. The installer closes this process.
pub fn run_installer(bytes: &[u8], version: &str) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Installing an update is only supported on Windows".into());
    }
    let dir = std::env::temp_dir().join(format!("logbook-{version}-updater"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't prepare the update: {e}"))?;
    let path = dir.join(format!("Logbook_{version}_x64-setup.exe"));
    std::fs::write(&path, bytes).map_err(|e| format!("Couldn't prepare the update: {e}"))?;
    std::process::Command::new(&path)
        .args(["/P", "/UPDATE", "/R"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't start the installer: {e}"))
}

/// Asks GitHub for the latest release's `latest.json`.
pub fn fetch_latest() -> Result<String, String> {
    let mut resp =
        ureq::get(logbook_app::update::LATEST_JSON).call().map_err(|e| format!("Couldn't check for updates: {e}"))?;
    resp.body_mut().read_to_string().map_err(|e| format!("Couldn't check for updates: {e}"))
}
