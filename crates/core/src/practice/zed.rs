//! Finding and starting Zed. The command line is built by pure functions; only
//! [`open`] touches the system.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{Error, Result};

/// Where Zed's installer puts the CLI, under `%LOCALAPPDATA%`.
const INSTALL_SUBPATH: [&str; 3] = ["Programs", "Zed", "bin"];

/// A program and its arguments, as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZedCommand {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}

/// Where to look for Zed, in order: each PATH entry, then the default install.
pub fn zed_candidates(path_var: Option<&OsStr>, local_app_data: Option<&Path>) -> Vec<PathBuf> {
    let exe = format!("zed{}", std::env::consts::EXE_SUFFIX);
    let mut found: Vec<PathBuf> = path_var
        .map(|paths| {
            std::env::split_paths(paths)
                .map(|dir| dir.join(&exe))
                .collect()
        })
        .unwrap_or_default();
    if let Some(base) = local_app_data {
        let mut dir = base.to_path_buf();
        dir.extend(INSTALL_SUBPATH);
        found.push(dir.join("zed.exe"));
    }
    found
}

/// The first candidate that is a file.
pub fn find_zed(path_var: Option<&OsStr>, local_app_data: Option<&Path>) -> Option<PathBuf> {
    zed_candidates(path_var, local_app_data)
        .into_iter()
        .find(|candidate| candidate.is_file())
}

/// `zed.exe <folder> <folder>\<source>`. No `--wait` and no `-n`: Zed opens the
/// folder in the current window and hands back at once.
pub fn zed_command(program: &Path, folder: &Path, source_file: &str) -> ZedCommand {
    ZedCommand {
        program: program.to_path_buf(),
        args: vec![
            folder.as_os_str().to_owned(),
            folder.join(source_file).into_os_string(),
        ],
    }
}

/// Zed found on this machine, from the real environment.
pub fn locate_zed() -> Option<PathBuf> {
    locate_zed_in(|name| std::env::var_os(name))
}

/// [`locate_zed`] with the environment passed in.
fn locate_zed_in(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let path_var = env("PATH");
    let local = env("LOCALAPPDATA").map(PathBuf::from);
    find_zed(path_var.as_deref(), local.as_deref())
}

/// Whether Zed was found, and where. Settings and the Practice screen show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ZedStatus {
    pub found: bool,
    pub path: Option<String>,
}

impl ZedStatus {
    pub fn locate() -> Self {
        Self::from(locate_zed())
    }
}

impl From<Option<PathBuf>> for ZedStatus {
    fn from(path: Option<PathBuf>) -> Self {
        let path = path.map(|p| p.to_string_lossy().into_owned());
        Self {
            found: path.is_some(),
            path,
        }
    }
}

/// Starts Zed on the folder and returns without waiting. A missing Zed is `ToolMissing`.
pub fn open(folder: &Path, source_file: &str) -> Result<()> {
    let program = locate_zed().ok_or_else(|| {
        Error::ToolMissing("Zed was not found. Install Zed, or add its folder to PATH.".to_owned())
    })?;
    let command = zed_command(&program, folder, source_file);
    let mut process = std::process::Command::new(&command.program);
    process
        .args(&command.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        process.creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW);
    }
    let mut child = process.spawn()?;
    // Reaps the process. Exit 0 means Zed opened; nothing waits on the result.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_line_is_folder_then_source_without_wait_or_new_window() {
        let command = zed_command(
            Path::new("zed.exe"),
            Path::new("sol/codeforces/1950C"),
            "Main.java",
        );
        assert_eq!(command.program, PathBuf::from("zed.exe"));
        assert_eq!(
            command.args,
            vec![
                OsString::from("sol/codeforces/1950C"),
                Path::new("sol/codeforces/1950C")
                    .join("Main.java")
                    .into_os_string(),
            ]
        );
        assert!(command.args.iter().all(|a| a != "--wait" && a != "-n"));
    }

    #[test]
    fn candidates_are_path_entries_then_the_default_install() {
        let path = std::env::join_paths(["a", "b"]).unwrap();
        let found = zed_candidates(Some(&path), Some(Path::new("local")));
        let exe = format!("zed{}", std::env::consts::EXE_SUFFIX);
        assert_eq!(
            found,
            vec![
                Path::new("a").join(&exe),
                Path::new("b").join(&exe),
                Path::new("local")
                    .join("Programs")
                    .join("Zed")
                    .join("bin")
                    .join("zed.exe"),
            ]
        );
        assert!(zed_candidates(None, None).is_empty());
    }

    #[test]
    fn find_zed_returns_the_first_existing_file() {
        let dir = crate::test_dir::unique_dir("zed").unwrap();
        let bin = dir.join("Programs").join("Zed").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        assert_eq!(find_zed(None, Some(&dir)), None);
        std::fs::write(bin.join("zed.exe"), "").unwrap();
        assert_eq!(find_zed(None, Some(&dir)), Some(bin.join("zed.exe")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn locate_zed_reads_path_then_local_app_data() {
        let dir = crate::test_dir::unique_dir("locate-zed").unwrap();
        let on_path = dir.join("onpath");
        let bin = dir.join("Programs").join("Zed").join("bin");
        std::fs::create_dir_all(&on_path).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        let path = std::env::join_paths([on_path.clone()]).unwrap();
        let env = |name: &str| match name {
            "PATH" => Some(path.clone()),
            "LOCALAPPDATA" => Some(dir.clone().into_os_string()),
            _ => None,
        };
        assert_eq!(locate_zed_in(env), None);

        std::fs::write(bin.join("zed.exe"), "").unwrap();
        assert_eq!(locate_zed_in(env), Some(bin.join("zed.exe")));

        let exe = format!("zed{}", std::env::consts::EXE_SUFFIX);
        std::fs::write(on_path.join(&exe), "").unwrap();
        assert_eq!(locate_zed_in(env), Some(on_path.join(exe)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_zed_status_carries_the_found_path() {
        let found = ZedStatus::from(Some(PathBuf::from("zed.exe")));
        assert!(found.found);
        assert_eq!(found.path.as_deref(), Some("zed.exe"));
        let missing = ZedStatus::from(None);
        assert!(!missing.found);
        assert_eq!(missing.path, None);
    }
}
