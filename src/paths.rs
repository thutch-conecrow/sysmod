use std::env;
use std::path::PathBuf;

/// Default catalog filename.
const DEFAULT_CATALOG: &str = "sysmod.toml";

/// Returns the path to the catalog file.
///
/// If `SYSMOD_CATALOG` is set, uses that path directly.
/// Otherwise, uses `sysmod.toml` in the current directory.
pub fn catalog_path() -> PathBuf {
    if let Ok(path) = env::var("SYSMOD_CATALOG") {
        return PathBuf::from(path);
    }
    PathBuf::from(DEFAULT_CATALOG)
}
