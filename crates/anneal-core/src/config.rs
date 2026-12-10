use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{Error, err};

const DEFAULT_RETENTION: f32 = 0.9;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RetentionFile {
    retention: f64,
}

/// The person's retention target.
///
/// It is read from `$XDG_CONFIG_HOME/anneal/config.toml`, or
/// `~/.config/anneal/config.toml`. The library default is 0.9. A missing file
/// leaves the default. A file that exists and is not this record, names an
/// unknown key, or sets a target outside 0.5 through 0.99 is an error. The
/// target belongs to the person, not to a course, and is never written into
/// the log.
pub fn retention_target() -> Result<f32, Error> {
    if let Some(path) = user_config_path() {
        if let Some(value) = read_retention(&path)? {
            return Ok(value);
        }
    }
    Ok(DEFAULT_RETENTION)
}

fn user_config_path() -> Option<PathBuf> {
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("anneal").join("config.toml"));
    }
    std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config/anneal/config.toml"))
}

fn read_retention(path: &Path) -> Result<Option<f32>, Error> {
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|error| err(error.to_string()))?;
    let parsed: RetentionFile = toml::from_str(&text).map_err(|error| {
        err(format!(
            "{} is not a retention file: {error}",
            path.display()
        ))
    })?;
    if !parsed.retention.is_finite() || !(0.5..=0.99).contains(&parsed.retention) {
        return Err(err(format!(
            "retention in {} must be from 0.5 through 0.99",
            path.display()
        )));
    }
    Ok(Some(parsed.retention as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_sets_the_target_and_a_bad_file_is_refused() {
        let dir = std::env::temp_dir().join(format!("anneal-config-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("config.toml");
        assert_eq!(read_retention(&path).unwrap(), None);
        fs::write(&path, "retention = 0.8\n").unwrap();
        assert_eq!(read_retention(&path).unwrap(), Some(0.8));
        fs::write(&path, "retention = 0.2\n").unwrap();
        assert!(read_retention(&path).is_err());
        fs::write(&path, "retention = 0.9\nkept = true\n").unwrap();
        assert!(read_retention(&path).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
