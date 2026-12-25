//! Error type shared by the core, CLI and GUI.

/// Errors returned by core operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The transport rejected an operation or the device did not answer.
    #[error("transport error: {0}")]
    Transport(String),
    /// A frame or payload did not match the expected wire format.
    #[error("protocol error: {0}")]
    Protocol(String),
    /// The device reported the busy acknowledgement.
    #[error("device is busy (ack=0x02)")]
    Busy,
    /// The requested feature is not available for this device or build.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// A device, entry or file was not found.
    #[error("not found: {0}")]
    NotFound(String),
    /// A caller supplied an invalid value.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// The build has no real hardware backend enabled.
    #[error("hardware access is disabled in this build; only the mock backend is available")]
    HardwareDisabled,
    /// JSON serialization or deserialization failed.
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
}

/// Convenience alias used across the workspace.
pub type Result<T> = std::result::Result<T, Error>;
