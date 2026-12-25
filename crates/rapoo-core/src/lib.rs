//! Transport-independent core for the Rapoo Linux project.
//!
//! The crate is deliberately free of OS, GUI and HID dependencies:
//!
//! * [`protocol`] contains pure encoders/decoders for the frames observed in
//!   the official AHUB 2.0 web driver.
//! * [`transport`] defines the narrow synchronous HID boundary and a scripted
//!   in-memory implementation for tests.
//! * [`catalog`] embeds the device metadata extracted from the official bundle,
//!   and [`assets`] maps manifest asset directories/colours to official CDN
//!   URLs and the local cache.
//! * [`demo`] provides a deterministic, in-memory device so the CLI and UI can
//!   be developed without opening real hardware.
//!
//! Nothing in this crate opens a HID device or performs network I/O.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod assets;
pub mod catalog;
pub mod demo;
pub mod error;
pub mod model;
pub mod protocol;
pub mod transport;

pub use catalog::{Catalog, CatalogEntry, CatalogStats};
pub use error::{Error, Result};
pub use model::*;
