//! Where the Swiss Ephemeris data files (`*.se1`) are read from.
//!
//! The engines already look them up (`engine_human_design::ephemeris`). This
//! module adds what a standalone tool needs: an explicit flag, one
//! environment variable of its own, and a default beside the binary that wins
//! over whatever folder the tool happens to be started in.

use engine_human_design::ephemeris::{
    has_ephemeris_files, resolve_ephemeris_path, EPHEMERIS_PATH_ENV_VARS,
};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Environment variable naming the data folder for this tool.
pub const EPHE_PATH_ENV: &str = "SELEMENE_EPHE_PATH";

/// Folder looked for beside the binary.
pub const BESIDE_BINARY: &str = "data/ephemeris";

/// Which data folder this run uses and why.
#[derive(Debug, Clone, Serialize)]
pub struct EphemerisStatus {
    /// `None` means no data files were found: the engines then use the
    /// built-in Moshier approximation and mark their results `fallback_used`.
    pub path: Option<PathBuf>,
    /// How the folder was chosen.
    pub source: &'static str,
}

/// Folder beside the real binary (links to the binary are followed).
fn beside_binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = exe.canonicalize().unwrap_or(exe);
    Some(exe.parent()?.join(BESIDE_BINARY))
}

/// Choose the data folder for this process. Call once, before the first
/// calculation and before any thread is started: the choice is handed to the
/// engines through their own environment variable.
///
/// Order: `flag`, then `SELEMENE_EPHE_PATH`, then the engines' own variables
/// (`SWISS_EPHE_PATH`, `SWISS_EPHEMERIS_PATH`, `EPHEMERIS_DIR`), then
/// `data/ephemeris` beside the binary, then `data/ephemeris` in the working
/// directory or up to three folders above it.
///
/// A folder named by the flag or by `SELEMENE_EPHE_PATH` must hold `.se1`
/// files; anything else is an error rather than a silent fallback.
pub fn configure(flag: Option<&Path>) -> Result<EphemerisStatus, String> {
    let from_env = std::env::var(EPHE_PATH_ENV)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(PathBuf::from);
    let explicit = match (flag, from_env) {
        (Some(dir), _) => Some((dir.to_path_buf(), "--ephe-path")),
        (None, Some(dir)) => Some((dir, EPHE_PATH_ENV)),
        (None, None) => None,
    };

    let source = if let Some((dir, source)) = explicit {
        if !has_ephemeris_files(&dir) {
            return Err(format!(
                "{source}: no Swiss Ephemeris data files (*.se1) in {}",
                dir.display()
            ));
        }
        std::env::set_var(EPHEMERIS_PATH_ENV_VARS[0], &dir);
        source
    } else if EPHEMERIS_PATH_ENV_VARS
        .iter()
        .any(|name| std::env::var(name).is_ok_and(|value| has_ephemeris_files(Path::new(&value))))
    {
        "environment"
    } else if let Some(dir) = beside_binary().filter(|dir| has_ephemeris_files(dir)) {
        std::env::set_var(EPHEMERIS_PATH_ENV_VARS[0], &dir);
        "beside the binary"
    } else {
        "working directory"
    };

    let path = resolve_ephemeris_path();
    Ok(EphemerisStatus {
        source: if path.is_some() { source } else { "none" },
        path,
    })
}

impl EphemerisStatus {
    /// One line for people: where the data comes from, or what its absence means.
    pub fn describe(&self) -> String {
        match &self.path {
            Some(path) => format!("Swiss Ephemeris data: {} ({})", path.display(), self.source),
            None => format!(
                "Swiss Ephemeris data: none found. Planet positions use the built-in \
                 approximation and results are marked fallback_used. Pass --ephe-path <dir> \
                 or set {EPHE_PATH_ENV}."
            ),
        }
    }
}
