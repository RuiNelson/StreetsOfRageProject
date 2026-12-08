//! Running external programs with a search path that survives a stale environment:
//! a GUI app on macOS does not see Homebrew, and on Windows a freshly installed tool
//! is not on the PATH this process started with.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::{OnceLock, RwLock};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

static SEARCH_PATH: RwLock<Option<OsString>> = RwLock::new(None);

/// PowerShell running `script`, writing UTF-8: its default is the console code page of the system's
/// language (850 in Portuguese), which turned the `Á` of `Área de Trabalho` into U+FFFD.
#[cfg(windows)]
pub fn powershell(script: &str) -> Command {
    let script = format!("[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false); {script}");
    let mut command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", &script]).stdin(Stdio::null());
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command
}

#[cfg(windows)]
fn extra_directories() -> Vec<PathBuf> {
    // Machine and user PATH as stored in the registry, expanded.
    let script = "[Environment]::ExpandEnvironmentVariables([Environment]::GetEnvironmentVariable('Path','Machine') + ';' + [Environment]::GetEnvironmentVariable('Path','User'))";
    powershell(script)
        .output()
        .map(|out| std::env::split_paths(String::from_utf8_lossy(&out.stdout).trim()).collect())
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn extra_directories() -> Vec<PathBuf> {
    ["/opt/homebrew/bin", "/opt/homebrew/sbin", "/usr/local/bin", "/usr/local/sbin"]
        .map(PathBuf::from)
        .to_vec()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn extra_directories() -> Vec<PathBuf> {
    ["/usr/local/sbin", "/usr/local/bin", "/usr/sbin", "/usr/bin", "/sbin", "/bin"].map(PathBuf::from).to_vec()
}

/// The mounted AppImage (`$APPDIR`) when the Builder runs from one: its `AppRun` points
/// `LD_LIBRARY_PATH`, `PYTHONHOME`, `GST_PLUGIN_SYSTEM_PATH` and others into the bundle, and a
/// system program that inherits them breaks (python3 without its standard library, cmake with the
/// bundle's older libnghttp2; GitHub issue 14). The Builder itself keeps them: WebKit needs them.
pub fn appimage_directory() -> Option<&'static Path> {
    static DIRECTORY: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIRECTORY
        .get_or_init(|| {
            let inside = cfg!(target_os = "linux") && std::env::var_os("APPIMAGE").is_some();
            inside.then(|| std::env::var_os("APPDIR")).flatten().filter(|d| !d.is_empty()).map(PathBuf::from)
        })
        .as_deref()
}

/// `value`, a list of paths, without the ones inside `bundle`; `None` when nothing is left.
fn outside_bundle(value: &OsStr, bundle: &Path) -> Option<OsString> {
    let kept: Vec<PathBuf> =
        std::env::split_paths(value).filter(|p| !p.as_os_str().is_empty() && !p.starts_with(bundle)).collect();
    if kept.is_empty() { None } else { std::env::join_paths(kept).ok() }
}

/// The changes that give a child the system's environment back: every variable naming a path
/// inside `bundle` loses those paths (what `AppRun` prepended), or goes when nothing else is left.
fn host_environment(
    variables: impl Iterator<Item = (OsString, OsString)>,
    bundle: &Path,
) -> Vec<(OsString, Option<OsString>)> {
    variables
        .filter(|(name, value)| name != "PATH" && std::env::split_paths(value).any(|p| p.starts_with(bundle)))
        .map(|(name, value)| (name, outside_bundle(&value, bundle)))
        .collect()
}

fn child_environment() -> &'static [(OsString, Option<OsString>)] {
    static CHANGES: OnceLock<Vec<(OsString, Option<OsString>)>> = OnceLock::new();
    CHANGES.get_or_init(|| appimage_directory().map(|b| host_environment(std::env::vars_os(), b)).unwrap_or_default())
}

/// Recompute the search path; call before every round of checks or installs.
pub fn refresh_path() {
    let mut directories = extra_directories();
    if let Some(current) = std::env::var_os("PATH") {
        // Not the AppImage's own `usr/bin` (it carries an `xdg-open`, for one): the system's programs.
        directories
            .extend(std::env::split_paths(&current).filter(|d| appimage_directory().is_none_or(|b| !d.starts_with(b))));
    }
    let mut unique: Vec<PathBuf> = Vec::new();
    for directory in directories {
        if !directory.as_os_str().is_empty() && !unique.contains(&directory) {
            unique.push(directory);
        }
    }
    *SEARCH_PATH.write().unwrap() = std::env::join_paths(unique).ok();
}

fn search_path() -> OsString {
    if SEARCH_PATH.read().unwrap().is_none() {
        refresh_path();
    }
    SEARCH_PATH.read().unwrap().clone().unwrap_or_default()
}

/// Find an executable on the search path.
pub fn find_program(name: &str) -> Option<PathBuf> {
    let extensions: &[&str] = if cfg!(windows) { &["exe", "cmd", "bat"] } else { &[""] };
    std::env::split_paths(&search_path()).find_map(|directory| {
        extensions.iter().find_map(|extension| {
            let candidate = if extension.is_empty() {
                directory.join(name)
            } else {
                directory.join(format!("{name}.{extension}"))
            };
            candidate.is_file().then_some(candidate)
        })
    })
}

pub fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.env("PATH", search_path()).stdin(Stdio::null());
    for (name, value) in child_environment() {
        match value {
            Some(value) => command.env(name, value),
            None => command.env_remove(name),
        };
    }
    #[cfg(windows)]
    command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    command
}

/// Run `name args...` and return its output; `None` when the program is missing or cannot start.
pub fn run(name: &str, args: &[&str]) -> Option<Output> {
    command(&find_program(name)?).args(args).output().ok()
}

/// First non-empty line of stdout (or stderr) of a successful run.
pub fn first_line(name: &str, args: &[&str]) -> Option<String> {
    let output = run(name, args)?;
    if !output.status.success() {
        return None;
    }
    [&output.stdout, &output.stderr]
        .into_iter()
        .flat_map(|bytes| String::from_utf8_lossy(bytes).lines().map(|l| l.trim().to_owned()).collect::<Vec<_>>())
        .find(|line| !line.is_empty())
}

/// Feed `on_line` every line of a child's output as it arrives; progress meters redraw with `\r`,
/// so that ends a line too. Empty lines are skipped.
pub fn read_lines(mut reader: impl Read, mut on_line: impl FnMut(String)) {
    let mut pending = Vec::new();
    let mut flush = |pending: &mut Vec<u8>| {
        let line = String::from_utf8_lossy(pending).trim().to_owned();
        pending.clear();
        if !line.is_empty() {
            on_line(line);
        }
    };
    let mut buffer = [0u8; 4096];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(count) => {
                for &byte in &buffer[..count] {
                    if byte == b'\r' || byte == b'\n' {
                        flush(&mut pending);
                    } else {
                        pending.push(byte);
                    }
                }
            }
        }
    }
    flush(&mut pending);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(list: &[&str]) -> OsString {
        std::env::join_paths(list).unwrap()
    }

    #[test]
    fn the_appimage_environment_goes_back_to_the_system() {
        let bundle = Path::new("/tmp/.mount_StreetX/");
        let variables = [
            ("PYTHONHOME", paths(&["/tmp/.mount_StreetX/usr/"])),
            ("LD_LIBRARY_PATH", paths(&["/tmp/.mount_StreetX/usr/lib/", "/tmp/.mount_StreetX/lib", "/opt/mine/lib"])),
            ("XDG_DATA_DIRS", paths(&["/tmp/.mount_StreetX/usr/share", "/usr/local/share", "/usr/share"])),
            ("PATH", paths(&["/tmp/.mount_StreetX/usr/bin", "/usr/bin"])),
            ("HOME", paths(&["/home/player"])),
            ("APPIMAGE", paths(&["/home/player/StreetsOfRageBuilder.AppImage"])),
            ("SIMILAR", paths(&["/tmp/.mount_StreetXY/usr/lib"])),
        ]
        .map(|(name, value)| (OsString::from(name), value));

        let changes = host_environment(variables.into_iter(), bundle);
        let expected = vec![
            (OsString::from("PYTHONHOME"), None),
            (OsString::from("LD_LIBRARY_PATH"), Some(paths(&["/opt/mine/lib"]))),
            (OsString::from("XDG_DATA_DIRS"), Some(paths(&["/usr/local/share", "/usr/share"]))),
        ];
        assert_eq!(changes, expected);
    }

    #[test]
    fn outside_an_appimage_nothing_changes() {
        // `cargo test` does not run inside an AppImage.
        assert!(appimage_directory().is_none());
        assert!(child_environment().is_empty());
    }
}
