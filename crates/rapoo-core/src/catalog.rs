//! Embedded device catalog extracted from the official AHUB 2.0 bundle.
//!
//! The JSON file under `data/catalog.json` was generated from the static
//! manifests shipped in `index-Cb1PF5vF.js` on <https://hub.rapoo.com>.
//! It contains only metadata (no vendor assets or firmware).

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::model::DeviceKind;

const CATALOG_JSON: &str = include_str!("../data/catalog.json");

/// A HID collection filter from a manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestFilter {
    /// `default`, `update`, `updateWCH`, ...
    #[serde(rename = "type")]
    pub kind: String,
    /// HID usage page, when declared.
    pub usage_page: Option<u16>,
    /// HID usage, when declared.
    pub usage: Option<u16>,
}

/// One colour/edition variant declared by a manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorVariant {
    /// Manifest colour key (used in asset filenames such as `thumb_<key>.png`).
    pub key: String,
    /// Optional colour value: a `#rrggbb` string or a list of gradient stops.
    pub value: Option<serde_json::Value>,
    /// Optional localisation key for the colour name.
    pub name: Option<String>,
}

/// Metadata for one supported model.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogEntry {
    /// Model name as shown by the official software.
    pub model: String,
    /// Device kind (`mouse`, `keyboard`, `base`, `dongle`).
    pub kind: DeviceKind,
    /// Manifest driver identifier.
    pub driver: String,
    /// Manifest `mainControl` value.
    pub main_control: String,
    /// Receiver/dongle model when declared.
    pub dongle_model: Option<String>,
    /// USB vendor ID.
    pub vid: u16,
    /// All product IDs declared by the manifest.
    pub pids: Vec<u16>,
    /// Product ID used for the wired/default connection.
    pub current_pid: u16,
    /// Transport name (currently always `HID`).
    pub transport: String,
    /// Region channels declared by the manifest.
    pub regions: Vec<String>,
    /// Whether the manifest is included in the global build.
    pub global: bool,
    /// Declared HID collection filters.
    #[serde(default)]
    pub filters: Vec<ManifestFilter>,
    /// Manifest `ui.assetsDir` prefix, e.g. `manifests/VT9 MAX V2`.
    #[serde(default)]
    pub assets_dir: Option<String>,
    /// Manifest `ui.icon` identifier (for example `Hardware-Wireframe-Mouse`).
    #[serde(default)]
    pub icon: Option<String>,
    /// Manifest `layout.image` value (for example `frame` or `devices/base/base.png`).
    #[serde(default)]
    pub layout_image: Option<String>,
    /// Declared colour variants.
    #[serde(default)]
    pub colors: Vec<ColorVariant>,
    /// Default colour key (`ui.colors.current`).
    #[serde(default)]
    pub current_color: Option<String>,
}

/// Summary counts for the catalog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogStats {
    /// Total entries in the catalog.
    pub total: usize,
    /// Entries included in the global build.
    pub global: usize,
    /// Number of mice (global).
    pub mice: usize,
    /// Number of keyboards (global).
    pub keyboards: usize,
    /// Number of bases/docks (global).
    pub bases: usize,
    /// Number of dongles (global).
    pub dongles: usize,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(|| match Catalog::load_embedded() {
    Ok(catalog) => catalog,
    Err(error) => panic!("embedded catalog is invalid: {error}"),
});

/// The embedded catalog of supported models.
#[derive(Clone, Debug)]
pub struct Catalog {
    entries: Vec<CatalogEntry>,
}

impl Catalog {
    /// Parse the JSON compiled into the binary.
    pub fn load_embedded() -> Result<Self> {
        let entries: Vec<CatalogEntry> = serde_json::from_str(CATALOG_JSON)?;
        if entries.is_empty() {
            return Err(Error::Protocol("embedded catalog is empty".to_owned()));
        }
        Ok(Self { entries })
    }

    /// Shared process-wide catalog.
    pub fn global() -> &'static Self {
        &CATALOG
    }

    /// All entries, including region-specific ones.
    pub fn entries(&self) -> &[CatalogEntry] {
        &self.entries
    }

    /// Entries included in the global build, sorted by kind and model.
    pub fn global_entries(&self) -> impl Iterator<Item = &CatalogEntry> {
        self.entries.iter().filter(|entry| entry.global)
    }

    /// Filter entries.
    pub fn filter(
        &self,
        kind: Option<DeviceKind>,
        include_regional: bool,
        query: &str,
    ) -> Vec<&CatalogEntry> {
        let needle = query.trim().to_ascii_lowercase();
        self.entries
            .iter()
            .filter(|entry| include_regional || entry.global)
            .filter(|entry| kind.is_none_or(|kind| entry.kind == kind))
            .filter(|entry| {
                needle.is_empty()
                    || entry.model.to_ascii_lowercase().contains(&needle)
                    || entry.driver.to_ascii_lowercase().contains(&needle)
            })
            .collect()
    }

    /// Find a model by exact name (case-insensitive).
    pub fn find(&self, model: &str) -> Option<&CatalogEntry> {
        self.entries
            .iter()
            .find(|entry| entry.model.eq_ignore_ascii_case(model.trim()))
    }

    /// Resolve the default colour key for an entry (current, else first).
    pub fn default_color(entry: &CatalogEntry) -> Option<&str> {
        entry
            .current_color
            .as_deref()
            .or_else(|| entry.colors.first().map(|color| color.key.as_str()))
    }

    /// Counts for the global build.
    pub fn stats(&self) -> CatalogStats {
        let mut stats = CatalogStats {
            total: self.entries.len(),
            ..CatalogStats::default()
        };
        for entry in self.entries.iter().filter(|entry| entry.global) {
            stats.global += 1;
            match entry.kind {
                DeviceKind::Mouse => stats.mice += 1,
                DeviceKind::Keyboard => stats.keyboards += 1,
                DeviceKind::Base => stats.bases += 1,
                DeviceKind::Dongle => stats.dongles += 1,
                DeviceKind::Unknown => {}
            }
        }
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_catalog_parses() {
        let catalog = Catalog::load_embedded().expect("embedded catalog");
        assert!(catalog.entries().len() > 90);
        assert_eq!(catalog.entries().len(), 108);
        assert!(catalog.find("VT9 MAX V2").is_some());
    }

    #[test]
    fn catalog_stats_are_consistent() {
        let catalog = Catalog::load_embedded().expect("embedded catalog");
        let stats = catalog.stats();
        assert_eq!(
            stats.global,
            stats.mice + stats.keyboards + stats.bases + stats.dongles
        );
        assert!(stats.mice >= 70);
    }
}
