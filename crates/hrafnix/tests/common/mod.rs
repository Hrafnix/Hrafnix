//! Shared fixtures and helpers for CLI integration tests.

use std::fs;
use std::path::PathBuf;
use std::process::{self, Command};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

/// Builds a [`Command`] for the `hrafnix` binary with hotpath's background
/// metrics server and console report disabled so parallel `--all-features`
/// test processes do not contend for port `6770` or pollute stdout.
pub(crate) fn hrafnix_command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_hrafnix"));
    command.env("HOTPATH_METRICS_SERVER_OFF", "1");
    command.env("HOTPATH_OUTPUT_FORMAT", "none");
    command
}

/// Isolated temporary directory for a Hrafnix project fixture.
pub(crate) struct TempProject {
    /// Root path of the temporary project.
    pub(crate) root: PathBuf,
}

impl TempProject {
    /// Creates a uniquely named temporary project directory.
    pub(crate) fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let root = std::env::temp_dir().join(format!("hrafnix-cli-{}-{nonce}-{id}", process::id()));
        fs::create_dir(&root).expect("failed to create temp project dir");
        Self { root }
    }

    /// Writes `contents` to `relative_path` under the project root, creating parent directories.
    pub(crate) fn write_file(&self, relative_path: &str, contents: &str) {
        let full_path = self.root.join(relative_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("failed to create parent directory");
        }
        fs::write(&full_path, contents).expect("failed to write fixture file");
    }
}

impl Drop for TempProject {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.root));
    }
}
