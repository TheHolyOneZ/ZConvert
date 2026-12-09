use crate::error::AppError;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::watch;

pub const PANDOC_SIDECAR: &str = "zconvert-pandoc";
const MIN_BINARY_BYTES: u64 = 1024;
const TOOL_TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, Clone, Default)]
pub struct Tools {
    pub pandoc: Option<PathBuf>,
    pub soffice: Option<PathBuf>,
}

impl Tools {
    pub fn locate() -> Tools {
        Tools {
            pandoc: locate_pandoc(),
            soffice: locate_soffice(),
        }
    }
}

fn exe_name(name: &str) -> String {
    if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    }
}

fn host_triple() -> String {
    let os = match std::env::consts::OS {
        "windows" => "pc-windows-msvc",
        "macos" => "apple-darwin",
        _ => "unknown-linux-gnu",
    };
    format!("{}-{}", std::env::consts::ARCH, os)
}

fn usable(path: &Path) -> bool {
    path.is_file()
        && path
            .metadata()
            .map(|m| m.len() >= MIN_BINARY_BYTES)
            .unwrap_or(false)
}

fn on_path(names: &[&str]) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&paths) {
        for name in names {
            let candidate = dir.join(exe_name(name));
            if usable(&candidate) {
                return Some(candidate);
            }
        }
    }
    None
}

pub fn locate_pandoc() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ZCONVERT_PANDOC").map(PathBuf::from) {
        return usable(&path).then_some(path);
    }

    let mut bundled = Vec::new();
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        bundled.push(dir.join(exe_name(PANDOC_SIDECAR)));
        bundled.push(dir.join(exe_name(&format!("{PANDOC_SIDECAR}-{}", host_triple()))));
    }
    if cfg!(debug_assertions) {
        if let Some(dir) = option_env!("CARGO_MANIFEST_DIR") {
            bundled.push(
                Path::new(dir)
                    .join("binaries")
                    .join(exe_name(&format!("{PANDOC_SIDECAR}-{}", host_triple()))),
            );
        }
    }

    bundled
        .into_iter()
        .find(|p| usable(p))
        .or_else(|| on_path(&["pandoc"]))
}

pub fn locate_soffice() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ZCONVERT_SOFFICE").map(PathBuf::from) {
        return usable(&path).then_some(path);
    }

    let mut known: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
            if let Some(root) = std::env::var_os(var) {
                let program = PathBuf::from(root).join("LibreOffice").join("program");
                known.push(program.join("soffice.com"));
                known.push(program.join("soffice.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        known.push(PathBuf::from(
            "/Applications/LibreOffice.app/Contents/MacOS/soffice",
        ));
        if let Some(home) = std::env::var_os("HOME") {
            known.push(
                PathBuf::from(home).join("Applications/LibreOffice.app/Contents/MacOS/soffice"),
            );
        }
    } else {
        known.push(PathBuf::from("/usr/lib/libreoffice/program/soffice"));
        known.push(PathBuf::from("/usr/lib64/libreoffice/program/soffice"));
        known.push(PathBuf::from("/snap/bin/libreoffice"));
        known.push(PathBuf::from(
            "/var/lib/flatpak/exports/bin/org.libreoffice.LibreOffice",
        ));
        if let Some(home) = std::env::var_os("HOME") {
            known.push(
                PathBuf::from(home)
                    .join(".local/share/flatpak/exports/bin/org.libreoffice.LibreOffice"),
            );
        }
        if let Ok(entries) = std::fs::read_dir("/opt") {
            let mut opt: Vec<PathBuf> = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.starts_with("libreoffice"))
                })
                .map(|p| p.join("program").join("soffice"))
                .collect();
            opt.sort();
            opt.reverse();
            known.extend(opt);
        }
    }

    on_path(&["soffice", "libreoffice"]).or_else(|| known.into_iter().find(|p| p.is_file()))
}

pub async fn run(
    tool: &'static str,
    program: &Path,
    args: &[OsString],
    cancel: &mut watch::Receiver<bool>,
) -> Result<std::process::Output, AppError> {
    let mut command = tokio::process::Command::new(program);
    command
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let child = command.spawn().map_err(|e| AppError::ToolFailed {
        tool,
        detail: e.to_string(),
    })?;

    let output = tokio::select! {
        out = child.wait_with_output() => out.map_err(|e| AppError::ToolFailed { tool, detail: e.to_string() })?,
        _ = wait_cancelled(cancel) => return Err(AppError::Cancelled),
        _ = tokio::time::sleep(TOOL_TIMEOUT) => {
            return Err(AppError::ToolFailed { tool, detail: "it took longer than 5 minutes and was stopped".into() })
        }
    };

    if !output.status.success() {
        return Err(AppError::ToolFailed {
            tool,
            detail: summarize(&output.stderr).unwrap_or_else(|| {
                format!("it exited with code {}", output.status.code().unwrap_or(-1))
            }),
        });
    }
    Ok(output)
}

pub async fn wait_cancelled(cancel: &mut watch::Receiver<bool>) {
    loop {
        if *cancel.borrow() {
            return;
        }
        if cancel.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

pub fn summarize(stderr: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stderr);
    let line = text
        .lines()
        .map(str::trim)
        .rev()
        .find(|l| !l.is_empty() && !l.starts_with("[WARNING]") && !l.starts_with("Warning:"))?
        .to_string();
    let mut line: String = line.chars().take(240).collect();
    if line.ends_with('.') {
        line.pop();
    }
    Some(line)
}

pub fn file_url(path: &Path) -> String {
    let slash = path.to_string_lossy().replace('\\', "/");
    let encoded: String = slash
        .chars()
        .map(|c| match c {
            ' ' => "%20".to_string(),
            '#' => "%23".to_string(),
            '%' => "%25".to_string(),
            '?' => "%3F".to_string(),
            c => c.to_string(),
        })
        .collect();
    if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_files_do_not_count_as_binaries() {
        let dir = tempfile::tempdir().unwrap();
        let empty = dir.path().join("pandoc");
        std::fs::write(&empty, b"").unwrap();
        assert!(!usable(&empty));
        let real = dir.path().join("pandoc-real");
        std::fs::write(&real, vec![7u8; 4096]).unwrap();
        assert!(usable(&real));
    }

    #[test]
    fn summarize_keeps_the_last_real_error_line() {
        let stderr = b"[WARNING] Could not fetch resource\nUnknown input format foo.\n\n";
        assert_eq!(
            summarize(stderr).as_deref(),
            Some("Unknown input format foo")
        );
        assert_eq!(summarize(b"\n  \n"), None);
    }

    #[test]
    fn file_urls_escape_spaces() {
        let url = file_url(Path::new("/tmp/a folder/x#1"));
        assert_eq!(url, "file:///tmp/a%20folder/x%231");
        assert_eq!(file_url(Path::new("C:\\Temp\\p")), "file:///C:/Temp/p");
    }
}
