//! The Java toolchain behind Local runs. [`Toolchain`] is the seam: tests use a
//! scripted fake, the app uses [`JdkToolchain`]. Discovery and command lines are
//! pure functions so tests check them as data.

use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde::Serialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::{Error, Result};

/// Codeforces runs Java 21, so the owner's JDK compiles for 21 and needs 21+.
pub const JAVA_RELEASE: u32 = 21;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A program and its arguments, as data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}

/// What compiling produced. `output` is the compiler's own text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileOutcome {
    pub success: bool,
    pub output: String,
}

/// What one run of the program produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunOutput {
    pub stdout: String,
    pub stderr: String,
    /// `None` when the process was killed.
    pub exit_code: Option<i32>,
    pub elapsed_ms: u64,
    /// The wall limit ended the run.
    pub killed: bool,
}

/// Compiles a source file and runs the result. Two operations only.
pub trait Toolchain: Send + Sync {
    /// Compiles `source` into `build_dir`.
    fn compile(
        &self,
        source: &Path,
        build_dir: &Path,
    ) -> impl Future<Output = Result<CompileOutcome>> + Send;

    /// Runs `class` from `build_dir` with `stdin`, killing it after `wall_limit`.
    fn run(
        &self,
        build_dir: &Path,
        class: &str,
        stdin: &str,
        wall_limit: Duration,
    ) -> impl Future<Output = Result<RunOutput>> + Send;
}

/// `javac --release 21 -encoding UTF-8 -d <build dir> <source>`.
pub fn compile_command(javac: &Path, source: &Path, build_dir: &Path) -> CommandLine {
    CommandLine {
        program: javac.to_path_buf(),
        args: vec![
            "--release".into(),
            JAVA_RELEASE.to_string().into(),
            "-encoding".into(),
            "UTF-8".into(),
            "-d".into(),
            build_dir.as_os_str().to_owned(),
            source.as_os_str().to_owned(),
        ],
    }
}

/// `java -cp <build dir> <class>`.
pub fn run_command(java: &Path, build_dir: &Path, class: &str) -> CommandLine {
    CommandLine {
        program: java.to_path_buf(),
        args: vec!["-cp".into(), build_dir.as_os_str().to_owned(), class.into()],
    }
}

/// A `javac` and `java` pair to try.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JdkCandidate {
    pub javac: PathBuf,
    pub java: PathBuf,
}

/// Where to look, in order: `JAVA_HOME\bin`, then each PATH entry.
pub fn jdk_candidates(java_home: Option<&Path>, path_var: Option<&OsStr>) -> Vec<JdkCandidate> {
    let suffix = std::env::consts::EXE_SUFFIX;
    let pair = |dir: PathBuf| JdkCandidate {
        javac: dir.join(format!("javac{suffix}")),
        java: dir.join(format!("java{suffix}")),
    };
    let mut found: Vec<JdkCandidate> = java_home
        .map(|home| vec![pair(home.join("bin"))])
        .unwrap_or_default();
    if let Some(paths) = path_var {
        found.extend(std::env::split_paths(paths).map(pair));
    }
    found
}

/// The major version and full text in `javac -version` output: `javac 25.0.1`
/// is 25, and the old `javac 1.8.0_292` is 8.
pub fn parse_javac_version(output: &str) -> Option<(u32, String)> {
    let version = output
        .lines()
        .find_map(|line| line.trim().strip_prefix("javac "))?
        .trim()
        .to_owned();
    let mut parts = version.split(['.', '_', '-', '+']);
    let first: u32 = parts.next()?.parse().ok()?;
    let major = if first == 1 {
        parts.next()?.parse().ok()?
    } else {
        first
    };
    Some((major, version))
}

/// A JDK that is new enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jdk {
    pub javac: PathBuf,
    pub java: PathBuf,
    /// Full version text, for example `25.0.1`.
    pub version: String,
}

/// The first candidate whose `javac` and `java` are files and whose `probe`
/// reports a major version of 21 or more. `probe` returns the `javac -version`
/// text.
pub fn find_jdk(
    candidates: &[JdkCandidate],
    probe: impl Fn(&Path) -> Option<String>,
) -> Option<Jdk> {
    candidates.iter().find_map(|candidate| {
        if !candidate.javac.is_file() || !candidate.java.is_file() {
            return None;
        }
        let (major, version) = parse_javac_version(&probe(&candidate.javac)?)?;
        (major >= JAVA_RELEASE).then(|| Jdk {
            javac: candidate.javac.clone(),
            java: candidate.java.clone(),
            version,
        })
    })
}

/// Runs `javac -version` and returns what it printed.
fn probe_javac(javac: &Path) -> Option<String> {
    let mut process = std::process::Command::new(javac);
    process.arg("-version").stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(CREATE_NO_WINDOW);
    }
    let output = process.output().ok()?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Some(text)
}

/// A JDK 21 or newer on this machine, from the real environment. Blocks while it
/// runs `javac -version`; call it off the async runtime.
pub fn locate_jdk() -> Option<Jdk> {
    let java_home = std::env::var_os("JAVA_HOME").map(PathBuf::from);
    let path_var = std::env::var_os("PATH");
    let candidates = jdk_candidates(java_home.as_deref(), path_var.as_deref());
    find_jdk(&candidates, probe_javac)
}

/// The real toolchain: a located JDK.
#[derive(Debug, Clone)]
pub struct JdkToolchain {
    jdk: Jdk,
}

impl JdkToolchain {
    pub fn new(jdk: Jdk) -> Self {
        Self { jdk }
    }

    /// `ToolMissing` when no JDK 21 or newer is found. Blocks briefly.
    pub fn locate() -> Result<Self> {
        locate_jdk().map(Self::new).ok_or_else(|| {
            Error::ToolMissing(
                "No JDK 21 or newer was found. Set JAVA_HOME, or add javac and java to PATH."
                    .to_owned(),
            )
        })
    }
}

/// Everything a pipe yields until it closes, as lossy UTF-8.
async fn read_all<R: tokio::io::AsyncRead + Unpin>(pipe: Option<R>) -> String {
    let mut bytes = Vec::new();
    if let Some(mut pipe) = pipe {
        let _ = pipe.read_to_end(&mut bytes).await;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// Stops the process and reaps it. On Windows the JDK's `java.exe` can start a
/// second `java.exe` that does the work, and killing only the first leaves it
/// running, so `taskkill /T` ends the whole tree first.
async fn kill_tree(child: &mut tokio::process::Child) {
    #[cfg(windows)]
    if let Some(pid) = child.id() {
        let mut taskkill = tokio::process::Command::new("taskkill");
        taskkill
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        let _ = taskkill.status().await;
    }
    let _ = child.kill().await;
}

fn process(command: &CommandLine) -> tokio::process::Command {
    let mut process = tokio::process::Command::new(&command.program);
    process.args(&command.args).kill_on_drop(true);
    #[cfg(windows)]
    process.creation_flags(CREATE_NO_WINDOW);
    process
}

impl Toolchain for JdkToolchain {
    async fn compile(&self, source: &Path, build_dir: &Path) -> Result<CompileOutcome> {
        let command = compile_command(&self.jdk.javac, source, build_dir);
        let output = process(&command).stdin(Stdio::null()).output().await?;
        let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        Ok(CompileOutcome {
            success: output.status.success(),
            output: text,
        })
    }

    async fn run(
        &self,
        build_dir: &Path,
        class: &str,
        stdin: &str,
        wall_limit: Duration,
    ) -> Result<RunOutput> {
        let command = run_command(&self.jdk.java, build_dir, class);
        let mut child = process(&command)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let input = stdin.as_bytes().to_vec();
        if let Some(mut pipe) = child.stdin.take() {
            // The program may exit without reading everything; that is not an error.
            tokio::spawn(async move {
                let _ = pipe.write_all(&input).await;
            });
        }
        let stdout = tokio::spawn(read_all(child.stdout.take()));
        let stderr = tokio::spawn(read_all(child.stderr.take()));
        let started = Instant::now();
        let waited = tokio::time::timeout(wall_limit, child.wait()).await;
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        Ok(match waited {
            Ok(status) => {
                let status = status?;
                RunOutput {
                    stdout: stdout.await.unwrap_or_default(),
                    stderr: stderr.await.unwrap_or_default(),
                    exit_code: status.code(),
                    elapsed_ms,
                    killed: false,
                }
            }
            Err(_) => {
                // Kill and reap, so no process outlives the run.
                kill_tree(&mut child).await;
                stdout.abort();
                stderr.abort();
                RunOutput {
                    stdout: String::new(),
                    stderr: String::new(),
                    exit_code: None,
                    elapsed_ms,
                    killed: true,
                }
            }
        })
    }
}

/// What Settings and Practice show about the JDK.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JdkStatus {
    pub found: bool,
    pub version: Option<String>,
    pub path: Option<String>,
}

impl JdkStatus {
    /// Blocks while it probes; call it off the async runtime.
    pub fn locate() -> Self {
        Self::from(locate_jdk())
    }
}

impl From<Option<Jdk>> for JdkStatus {
    fn from(jdk: Option<Jdk>) -> Self {
        Self {
            found: jdk.is_some(),
            path: jdk.as_ref().map(|j| j.javac.to_string_lossy().into_owned()),
            version: jdk.map(|j| j.version),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(args: &[OsString]) -> Vec<&str> {
        args.iter().map(|a| a.to_str().unwrap()).collect()
    }

    #[test]
    fn compile_command_targets_java_21_with_utf8_into_the_build_dir() {
        let command = compile_command(
            Path::new("jdk/bin/javac"),
            Path::new("sol/Main.java"),
            Path::new("cache/build/7"),
        );
        assert_eq!(command.program, PathBuf::from("jdk/bin/javac"));
        assert_eq!(
            strs(&command.args),
            [
                "--release",
                "21",
                "-encoding",
                "UTF-8",
                "-d",
                "cache/build/7",
                "sol/Main.java"
            ]
        );
    }

    #[test]
    fn run_command_is_classpath_then_class() {
        let command = run_command(
            Path::new("jdk/bin/java"),
            Path::new("cache/build/7"),
            "Solution",
        );
        assert_eq!(strs(&command.args), ["-cp", "cache/build/7", "Solution"]);
    }

    #[test]
    fn candidates_are_java_home_bin_then_each_path_entry() {
        let path = std::env::join_paths(["a", "b"]).unwrap();
        let found = jdk_candidates(Some(Path::new("home")), Some(&path));
        let suffix = std::env::consts::EXE_SUFFIX;
        let javac: Vec<PathBuf> = found.iter().map(|c| c.javac.clone()).collect();
        assert_eq!(
            javac,
            vec![
                Path::new("home").join("bin").join(format!("javac{suffix}")),
                Path::new("a").join(format!("javac{suffix}")),
                Path::new("b").join(format!("javac{suffix}")),
            ]
        );
        assert_eq!(
            found[0].java,
            Path::new("home").join("bin").join(format!("java{suffix}"))
        );
        assert!(jdk_candidates(None, None).is_empty());
    }

    #[test]
    fn parses_new_and_old_version_text() {
        assert_eq!(
            parse_javac_version("javac 25.0.1\n"),
            Some((25, "25.0.1".to_owned()))
        );
        assert_eq!(
            parse_javac_version("\njavac 21"),
            Some((21, "21".to_owned()))
        );
        assert_eq!(
            parse_javac_version("javac 1.8.0_292"),
            Some((8, "1.8.0_292".to_owned()))
        );
        assert_eq!(
            parse_javac_version("javac 22-ea"),
            Some((22, "22-ea".to_owned()))
        );
        assert_eq!(parse_javac_version("command not found"), None);
    }

    #[test]
    fn find_jdk_skips_old_and_missing_and_takes_the_first_new_one() {
        let dir = crate::test_dir::unique_dir("jdk").unwrap();
        let make = |name: &str| {
            let bin = dir.join(name);
            std::fs::create_dir_all(&bin).unwrap();
            let suffix = std::env::consts::EXE_SUFFIX;
            std::fs::write(bin.join(format!("javac{suffix}")), "").unwrap();
            std::fs::write(bin.join(format!("java{suffix}")), "").unwrap();
            bin
        };
        let old = make("old");
        let new = make("new");
        let path = std::env::join_paths([dir.join("none"), old.clone(), new.clone()]).unwrap();
        let candidates = jdk_candidates(None, Some(&path));
        let probe = |javac: &Path| {
            Some(if javac.starts_with(&old) {
                "javac 17.0.2".to_owned()
            } else {
                "javac 25.0.1".to_owned()
            })
        };
        let jdk = find_jdk(&candidates, probe).unwrap();
        assert!(jdk.javac.starts_with(&new));
        assert_eq!(jdk.version, "25.0.1");
        assert_eq!(find_jdk(&candidates, |_| Some("javac 17".to_owned())), None);
        assert_eq!(find_jdk(&candidates, |_| None), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_jdk_status_is_not_found() {
        let status = JdkStatus::from(None);
        assert!(!status.found);
        assert_eq!(status.version, None);
        assert_eq!(status.path, None);
    }
}
