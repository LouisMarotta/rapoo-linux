//! Official AHUB asset paths, URL resolution and local cache lookup.
//!
//! The manifests declare `ui.assetsDir` plus colour keys; the web bundle builds
//! filenames such as `thumb_<key>.png` (device cards), `func_<key>.png` (mouse
//! device view), `frame-light.png` / `frame-dark.png` (keyboards) and
//! `func_base.png` (docks). These helpers keep that logic in one place and
//! never perform network or filesystem writes.
//!
//! Downloaded files are stored under `<cache>/assets/<relative path>`. The
//! cache root can be overridden with `RAPOO_CACHE_DIR`; `RAPOO_ASSET_DIR` is an
//! optional read-only directory checked before the cache.

use std::path::{Component, Path, PathBuf};

use crate::catalog::{Catalog, CatalogEntry};
use crate::model::DeviceKind;

/// CDN base for official AHUB web assets.
pub const ASSET_BASE_URL: &str = "https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist";

/// Environment variable overriding the cache root (defaults to XDG cache).
pub const CACHE_DIR_ENV: &str = "RAPOO_CACHE_DIR";
/// Optional extra read-only asset directory checked before the cache.
pub const ASSET_DIR_ENV: &str = "RAPOO_ASSET_DIR";

/// Percent-encode a single URL path segment.
pub fn encode_segment(segment: &str) -> String {
    let mut out = String::with_capacity(segment.len());
    for byte in segment.bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~');
        if unreserved {
            out.push(char::from(byte));
        } else {
            use std::fmt::Write as _;
            let _ = write!(&mut out, "%{byte:02X}");
        }
    }
    out
}

/// Validate a manifest-relative asset path and return it as a safe relative
/// path. Rejects absolute paths, empty segments, `.`/`..`, backslashes and NUL.
pub fn safe_relative_path(relative: &str) -> Option<PathBuf> {
    if relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || relative.contains('\0')
    {
        return None;
    }
    let mut path = PathBuf::new();
    for segment in relative.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return None;
        }
        path.push(segment);
    }
    if path
        .components()
        .all(|component| matches!(component, Component::Normal(_)))
    {
        Some(path)
    } else {
        None
    }
}

/// Encode a relative asset path into a URL-safe path (slashes preserved).
pub fn encode_relative_path(relative: &str) -> Option<String> {
    safe_relative_path(relative)?;
    Some(
        relative
            .split('/')
            .map(encode_segment)
            .collect::<Vec<_>>()
            .join("/"),
    )
}

/// Resolve a manifest-relative path to the official CDN URL.
pub fn asset_url(relative: &str) -> Option<String> {
    Some(format!(
        "{ASSET_BASE_URL}/{}",
        encode_relative_path(relative)?
    ))
}

/// Cache root (`$RAPOO_CACHE_DIR` or `$XDG_CACHE_HOME/rapoo-linux` or
/// `$HOME/.cache/rapoo-linux`).
pub fn cache_root() -> PathBuf {
    if let Some(value) = std::env::var_os(CACHE_DIR_ENV)
        && !value.is_empty()
    {
        return PathBuf::from(value);
    }
    if let Some(value) = std::env::var_os("XDG_CACHE_HOME")
        && !value.is_empty()
    {
        return PathBuf::from(value).join("rapoo-linux");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".cache").join("rapoo-linux");
    }
    PathBuf::from(".rapoo-linux-cache")
}

/// Directory holding cached asset trees (`<cache root>/assets`).
pub fn cache_assets_dir() -> PathBuf {
    cache_root().join("assets")
}

/// Path where a relative asset is cached (validated, no traversal).
pub fn cache_path(relative: &str) -> Option<PathBuf> {
    Some(cache_assets_dir().join(safe_relative_path(relative)?))
}

/// Optional extra read-only asset directory from `RAPOO_ASSET_DIR`.
pub fn extra_assets_dir() -> Option<PathBuf> {
    let value = std::env::var_os(ASSET_DIR_ENV)?;
    if value.is_empty() {
        None
    } else {
        Some(PathBuf::from(value))
    }
}

/// Find a cached asset on disk, checking `RAPOO_ASSET_DIR` first.
pub fn find_cached(relative: &str) -> Option<PathBuf> {
    let rel = safe_relative_path(relative)?;
    if let Some(extra) = extra_assets_dir() {
        let candidate = extra.join(&rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let candidate = cache_assets_dir().join(&rel);
    candidate.is_file().then_some(candidate)
}

/// Default colour key for an entry (current colour, else first series key).
pub fn default_color(entry: &CatalogEntry) -> Option<&str> {
    Catalog::default_color(entry)
}

/// Relative path of the home-card thumbnail: `<assetsDir>/thumb_<key>.png`.
pub fn thumb_relative(entry: &CatalogEntry, color: Option<&str>) -> Option<String> {
    let dir = entry.assets_dir.as_deref()?;
    let key = color
        .or_else(|| default_color(entry))
        .filter(|key| !key.is_empty())?;
    Some(format!("{dir}/thumb_{key}.png"))
}

/// Relative path of the main device image for the device page.
///
/// Keyboards use the theme-dependent `frame-light.png` / `frame-dark.png`;
/// mice use `func_<key>.png`; docks use `func_base.png`.
pub fn device_relative(entry: &CatalogEntry, dark: bool) -> Option<String> {
    let dir = entry.assets_dir.as_deref()?;
    match entry.kind {
        DeviceKind::Keyboard => Some(format!(
            "{dir}/frame-{}.png",
            if dark { "dark" } else { "light" }
        )),
        DeviceKind::Mouse => {
            let key = default_color(entry)?;
            Some(format!("{dir}/func_{key}.png"))
        }
        DeviceKind::Base => Some(format!("{dir}/func_base.png")),
        DeviceKind::Dongle | DeviceKind::Unknown => thumb_relative(entry, None),
    }
}

/// All relative asset paths worth caching for an entry.
///
/// With `all_colors = false` only the manifest's current colour is included.
/// Missing optional files (for example keyboard thumbs without colours) are
/// expected and ignored by the fetcher.
pub fn fetch_candidates(entry: &CatalogEntry, all_colors: bool) -> Vec<String> {
    let Some(dir) = entry.assets_dir.as_deref() else {
        return Vec::new();
    };
    if safe_relative_path(dir).is_none() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let colors: Vec<Option<String>> = if all_colors {
        if entry.colors.is_empty() {
            vec![None]
        } else {
            entry
                .colors
                .iter()
                .map(|color| Some(color.key.clone()))
                .collect()
        }
    } else {
        vec![default_color(entry).map(str::to_owned)]
    };

    for color in &colors {
        if let Some(relative) = thumb_relative(entry, color.as_deref()) {
            push_unique(&mut out, relative);
        }
        if entry.kind == DeviceKind::Mouse
            && let Some(key) = color.as_deref().filter(|key| !key.is_empty())
        {
            push_unique(&mut out, format!("{dir}/func_{key}.png"));
        }
    }

    match entry.kind {
        DeviceKind::Keyboard => {
            push_unique(&mut out, format!("{dir}/frame-light.png"));
            push_unique(&mut out, format!("{dir}/frame-dark.png"));
        }
        DeviceKind::Base => {
            for name in ["func_base.png", "func_light.png", "func_logo.png"] {
                push_unique(&mut out, format!("{dir}/{name}"));
            }
        }
        _ => {}
    }
    out
}

fn push_unique(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

/// True when a path is already present in the local cache.
pub fn is_cached(relative: &str) -> bool {
    find_cached(relative).is_some()
}

/// Return the file name portion of a relative path (for display).
pub fn file_name(relative: &str) -> &str {
    relative.rsplit('/').next().unwrap_or(relative)
}

/// Check whether a path exists under an explicit base directory (tests/helpers).
pub fn exists_under(base: &Path, relative: &str) -> bool {
    safe_relative_path(relative).is_some_and(|rel| base.join(rel).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_encoding_matches_vendor_paths() {
        let url = asset_url("manifests/VT9 MAX V2/thumb_Black.png").expect("url");
        assert_eq!(
            url,
            "https://hwsoft.rapoo.com/webdriver/AHUB_WEB/dist/manifests/VT9%20MAX%20V2/thumb_Black.png"
        );
        assert!(asset_url("manifests/V700diy-75/frame-light.png").is_some());
    }

    #[test]
    fn unsafe_paths_are_rejected() {
        for bad in [
            "",
            "/etc/passwd",
            "../secret",
            "a/../b",
            "a//b",
            "a/./b",
            "a\\b",
            "a\0b",
        ] {
            assert!(safe_relative_path(bad).is_none(), "accepted {bad:?}");
        }
        assert!(safe_relative_path("manifests/VT9 MAX V2/thumb_Black.png").is_some());
    }

    #[test]
    fn manifest_asset_helpers() {
        let catalog = Catalog::load_embedded().expect("catalog");
        let vt9 = catalog.find("VT9 MAX V2").expect("VT9 MAX V2");
        assert_eq!(vt9.assets_dir.as_deref(), Some("manifests/VT9 MAX V2"));
        assert_eq!(default_color(vt9), Some("Black"));
        assert_eq!(
            thumb_relative(vt9, None).as_deref(),
            Some("manifests/VT9 MAX V2/thumb_Black.png")
        );
        assert_eq!(
            device_relative(vt9, false).as_deref(),
            Some("manifests/VT9 MAX V2/func_Black.png")
        );
        assert!(
            fetch_candidates(vt9, false)
                .contains(&"manifests/VT9 MAX V2/thumb_Black.png".to_owned())
        );
        assert!(fetch_candidates(vt9, true).len() >= 6);

        let keyboard = catalog.find("V700diy-75").expect("keyboard");
        assert_eq!(
            device_relative(keyboard, true).as_deref(),
            Some("manifests/V700diy-75/frame-dark.png")
        );
        let base = catalog.find("P5 PLUS").expect("base");
        assert_eq!(
            device_relative(base, false).as_deref(),
            Some("manifests/P5 PLUS/func_base.png")
        );
    }
}
