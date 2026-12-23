//! Typed error definitions returned by native `obelus-pro` operations.

/// Error returned during scan deskew, OCR alignment, image encoding, or dossier export.
#[derive(Debug, thiserror::Error)]
pub enum ProError {
    /// Image dimensions, color type, or byte buffer length were invalid.
    #[error("invalid image: {0}")]
    InvalidImage(String),

    /// PNG decoding or encoding failed.
    #[error("PNG codec error: {0}")]
    PngCodec(String),

    /// The configured `tesseract` executable could not be found.
    #[error("tesseract executable unavailable: {0}")]
    TesseractUnavailable(String),

    /// Local OCR subprocess exceeded the configured timeout.
    #[error("OCR subprocess timed out after {timeout_ms} ms")]
    OcrTimeout { timeout_ms: u64 },

    /// Local OCR subprocess exited unsuccessfully.
    #[error("OCR subprocess failed (exit {exit_code:?}): {stderr}")]
    OcrFailed {
        exit_code: Option<i32>,
        stderr: String,
    },

    /// Tesseract TSV output did not match the expected schema.
    #[error("malformed Tesseract TSV: {0}")]
    MalformedTsv(String),

    /// Filesystem or process I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Error propagated from `obelus-core`.
    #[error(transparent)]
    Core(#[from] obelus_core::error::CoreError),
}

/// Convenience result alias using [`ProError`].
pub type ProResult<T> = Result<T, ProError>;
