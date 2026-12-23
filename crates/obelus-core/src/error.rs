//! Typed error definitions returned by `obelus-core` operations.

/// Error returned when parsing, validating, or rendering document inputs fails.
#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    /// Input bytes could not be parsed as a valid ZIP archive.
    #[error("invalid ZIP archive: {0}")]
    InvalidZip(String),

    /// An archive or entry exceeded configured decompression or nesting bounds.
    #[error("archive limit exceeded: {detail}")]
    ArchiveLimitExceeded { detail: String },

    /// A required OOXML archive entry was not present.
    #[error("missing required OOXML entry: {0}")]
    MissingEntry(&'static str),

    /// An OOXML XML part could not be parsed cleanly.
    #[error("malformed XML in {entry}: {detail}")]
    MalformedXml { entry: String, detail: String },

    /// Raster frame dimensions or byte buffer length were invalid.
    #[error("invalid raster frame: {detail}")]
    InvalidRaster { detail: String },

    /// Heatmap PNG encoding failed.
    #[error("failed to encode PNG: {0}")]
    PngEncode(String),

    /// JSON serialization or deserialization failed at a string boundary.
    #[error("JSON error: {0}")]
    Json(String),
}

/// Convenience result alias using [`CoreError`].
pub type CoreResult<T> = Result<T, CoreError>;
