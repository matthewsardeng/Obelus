//! Path validation, allowlist tracking, and bounded file I/O for native IPC commands.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// Maximum document byte size accepted by native desktop commands (50 MiB).
pub const MAX_INPUT_FILE_BYTES: u64 = 50 * 1024 * 1024;

const ALLOWED_INPUT_EXTENSIONS: &[&str] = &["pdf", "png", "jpg", "jpeg", "webp", "docx"];
const ALLOWED_EXPORT_EXTENSIONS: &[&str] = &["pdf", "html"];

/// Tracks canonical file paths explicitly chosen by the user via dialog or drop.
#[derive(Default)]
pub struct SelectedPathsState {
    allowed: Mutex<HashSet<PathBuf>>,
}

impl SelectedPathsState {
    /// Registers a canonicalized path as authorized for read commands.
    pub fn allow_path(&self, path: &Path) {
        if let Ok(mut guard) = self.allowed.lock() {
            guard.insert(path.to_path_buf());
        }
    }

    /// Returns whether `path` was previously selected by the user.
    pub fn is_allowed(&self, path: &Path) -> bool {
        self.allowed
            .lock()
            .map(|guard| guard.contains(path))
            .unwrap_or(false)
    }
}

fn check_basic_path(raw: &str) -> Result<PathBuf, String> {
    if raw.trim().is_empty() {
        return Err("path must not be empty".to_string());
    }
    if raw.contains('\0') {
        return Err("path must not contain NUL bytes".to_string());
    }
    let path = PathBuf::from(raw);
    for component in path.components() {
        if matches!(component, Component::ParentDir) {
            return Err("path traversal segments ('..') are not allowed".to_string());
        }
    }
    Ok(path)
}

fn has_extension(path: &Path, allowed: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| allowed.iter().any(|item| ext.eq_ignore_ascii_case(item)))
        .unwrap_or(false)
}

/// Validates and canonicalizes an input document path selected by the user.
pub fn canonicalize_input_path(raw: &str) -> Result<PathBuf, String> {
    let path = check_basic_path(raw)?;
    if !has_extension(&path, ALLOWED_INPUT_EXTENSIONS) {
        return Err("unsupported input file extension".to_string());
    }
    let canonical = path
        .canonicalize()
        .map_err(|e| format!("failed to resolve input path: {e}"))?;
    let meta = canonical
        .metadata()
        .map_err(|e| format!("failed to inspect input path: {e}"))?;
    if !meta.is_file() {
        return Err("input path must refer to a regular file".to_string());
    }
    Ok(canonical)
}

/// Reads a user-authorized file bounded to `max_bytes`.
pub fn read_allowed_file(
    raw: &str,
    state: &SelectedPathsState,
    max_bytes: u64,
) -> Result<(PathBuf, Vec<u8>), String> {
    let canonical = canonicalize_input_path(raw)?;
    if !state.is_allowed(&canonical) {
        return Err("file path was not selected through the dialog or drop handler".to_string());
    }
    let meta = canonical
        .metadata()
        .map_err(|e| format!("failed to inspect file metadata: {e}"))?;
    if meta.len() > max_bytes {
        return Err(format!(
            "file exceeds maximum size limit ({} > {} bytes)",
            meta.len(),
            max_bytes
        ));
    }

    let file = File::open(&canonical).map_err(|e| format!("failed to open file: {e}"))?;
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read file: {e}"))?;
    if (buf.len() as u64) > max_bytes {
        return Err(format!("file exceeds maximum size limit ({max_bytes} bytes)"));
    }

    Ok((canonical, buf))
}

/// Validates a dossier export destination path before writing bytes.
pub fn validate_export_path(raw: &str) -> Result<PathBuf, String> {
    let path = check_basic_path(raw)?;
    if !has_extension(&path, ALLOWED_EXPORT_EXTENSIONS) {
        return Err("export path must use a .pdf or .html extension".to_string());
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| "export path must include an existing parent directory".to_string())?;
    let file_name = path
        .file_name()
        .ok_or_else(|| "export path must include a file name".to_string())?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|e| format!("export directory does not exist: {e}"))?;
    if !canonical_parent.is_dir() {
        return Err("export parent path is not a directory".to_string());
    }
    Ok(canonical_parent.join(file_name))
}
