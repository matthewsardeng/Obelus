//! Typed Tauri v2 IPC commands wrapping `obelus-core` and `obelus-pro`.

use std::fs;
use std::path::Path;

use obelus_core::contracts::{
    AuditDossierInput, CriticalFinding, DiffReport, FileDigest, PageDelta,
};
use obelus_core::diff::{compare_word_boxes, WordBoxCompareRequest};
use obelus_core::digest::digest_bytes;
use obelus_core::docx::compare_docx;
use obelus_core::heatmap::{diff_raster_rgba, RasterDiffConfig, RasterFrame};
use obelus_pro::deskew::{align_translation, deskew_and_normalize};
use obelus_pro::dossier::render_dossier_pdf;
use obelus_pro::image::decode_png_rgba;
use obelus_pro::ocr::OcrConfig;
use obelus_pro::pipeline::compare_scan_vs_digital;
use obelus_pro::signature::detect_signatures_and_stamps as detect_marks_pro;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::security::{
    canonicalize_input_path, read_allowed_file, validate_export_path, SelectedPathsState,
    MAX_INPUT_FILE_BYTES,
};

fn file_display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "document".to_string())
}

fn is_docx_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("docx"))
        .unwrap_or(false)
}

fn is_png_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("png"))
        .unwrap_or(false)
}

/// Validates and registers file paths dropped onto the desktop window.
pub fn register_dropped_paths_impl(
    paths: Vec<String>,
    state: &SelectedPathsState,
) -> Result<Vec<String>, String> {
    let mut registered = Vec::with_capacity(paths.len());
    for raw in paths {
        let canonical = canonicalize_input_path(&raw)?;
        state.allow_path(&canonical);
        registered.push(canonical.to_string_lossy().into_owned());
    }
    Ok(registered)
}

/// Compares two authorized local files using `obelus-core` (DOCX) or `obelus-pro` (PNG scan).
pub fn compare_files_native_impl(
    path_a: &str,
    path_b: &str,
    state: &SelectedPathsState,
) -> Result<DiffReport, String> {
    let (canon_a, bytes_a) = read_allowed_file(path_a, state, MAX_INPUT_FILE_BYTES)?;
    let (canon_b, bytes_b) = read_allowed_file(path_b, state, MAX_INPUT_FILE_BYTES)?;
    let name_a = file_display_name(&canon_a);
    let name_b = file_display_name(&canon_b);

    if is_docx_path(&canon_a) && is_docx_path(&canon_b) {
        return compare_docx(&name_a, &bytes_a, &name_b, &bytes_b).map_err(|e| e.to_string());
    }
    if is_png_path(&canon_a) && is_png_path(&canon_b) {
        return compare_scan_vs_digital(&name_a, &bytes_a, &name_b, &bytes_b, &OcrConfig::default())
            .map_err(|e| e.to_string());
    }

    Err("native path comparison currently supports matching .docx or .png pairs".to_string())
}

/// Detects added or removed handwritten signatures and wet-ink stamps on an authorized PNG pair.
pub fn detect_signatures_and_stamps_impl(
    page: u32,
    path_a: &str,
    path_b: &str,
    state: &SelectedPathsState,
) -> Result<Vec<CriticalFinding>, String> {
    let (_canon_a, bytes_a) = read_allowed_file(path_a, state, MAX_INPUT_FILE_BYTES)?;
    let (_canon_b, bytes_b) = read_allowed_file(path_b, state, MAX_INPUT_FILE_BYTES)?;
    let img_a = decode_png_rgba(&bytes_a).map_err(|e| e.to_string())?;
    let img_b_raw = decode_png_rgba(&bytes_b).map_err(|e| e.to_string())?;
    let deskewed = deskew_and_normalize(&img_b_raw);
    let (aligned_b, _dx, _dy) = align_translation(&img_a, &deskewed.image, 24);
    Ok(detect_marks_pro(page, &img_a, &aligned_b))
}

/// Renders an A4 PDF 1.4 Audit Dossier and optionally writes it to a validated output path.
pub fn export_audit_dossier_pdf_impl(
    input: AuditDossierInput,
    output_path: Option<String>,
) -> Result<Vec<u8>, String> {
    let pdf_bytes = render_dossier_pdf(&input).map_err(|e| e.to_string())?;
    if let Some(raw_out) = output_path {
        let dest = validate_export_path(&raw_out)?;
        fs::write(&dest, &pdf_bytes)
            .map_err(|e| format!("failed to write audit dossier PDF: {e}"))?;
    }
    Ok(pdf_bytes)
}

#[tauri::command]
pub async fn open_file_dialog(
    app: tauri::AppHandle,
    state: State<'_, SelectedPathsState>,
    title: Option<String>,
    multiple: Option<bool>,
) -> Result<Vec<String>, String> {
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("Documents", &["pdf", "png", "jpg", "jpeg", "webp", "docx"]);
    if let Some(label) = title {
        dialog = dialog.set_title(label);
    }

    let picked = if multiple.unwrap_or(true) {
        dialog.blocking_pick_files().unwrap_or_default()
    } else {
        dialog.blocking_pick_file().into_iter().collect()
    };

    let mut out = Vec::with_capacity(picked.len());
    for file_path in picked {
        if let Ok(path) = file_path.into_path() {
            let canonical = canonicalize_input_path(&path.to_string_lossy())?;
            state.allow_path(&canonical);
            out.push(canonical.to_string_lossy().into_owned());
        }
    }
    Ok(out)
}

#[tauri::command]
pub fn register_dropped_paths(
    paths: Vec<String>,
    state: State<'_, SelectedPathsState>,
) -> Result<Vec<String>, String> {
    register_dropped_paths_impl(paths, &state)
}

#[tauri::command]
pub fn compare_files_native(
    path_a: String,
    path_b: String,
    state: State<'_, SelectedPathsState>,
) -> Result<DiffReport, String> {
    compare_files_native_impl(&path_a, &path_b, &state)
}

#[tauri::command]
pub fn digest_bytes_native(name: String, bytes: Vec<u8>, page_count: u32) -> FileDigest {
    digest_bytes(name, &bytes, page_count)
}

#[tauri::command]
pub fn compare_word_boxes_native(request: WordBoxCompareRequest) -> DiffReport {
    compare_word_boxes(request.file_a, request.file_b, &request.boxes_a, &request.boxes_b)
}

#[tauri::command]
pub fn compare_docx_bytes_native(
    name_a: String,
    bytes_a: Vec<u8>,
    name_b: String,
    bytes_b: Vec<u8>,
) -> Result<DiffReport, String> {
    compare_docx(&name_a, &bytes_a, &name_b, &bytes_b).map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn diff_raster_rgba_native(
    page: u32,
    width_a: u32,
    height_a: u32,
    rgba_a: Vec<u8>,
    width_b: u32,
    height_b: u32,
    rgba_b: Vec<u8>,
) -> Result<PageDelta, String> {
    diff_raster_rgba(
        page,
        RasterFrame {
            width: width_a,
            height: height_a,
            rgba: &rgba_a,
        },
        RasterFrame {
            width: width_b,
            height: height_b,
            rgba: &rgba_b,
        },
        RasterDiffConfig::default(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn detect_signatures_and_stamps(
    page: u32,
    path_a: String,
    path_b: String,
    state: State<'_, SelectedPathsState>,
) -> Result<Vec<CriticalFinding>, String> {
    detect_signatures_and_stamps_impl(page, &path_a, &path_b, &state)
}

#[tauri::command]
pub fn export_audit_dossier_pdf(
    input: AuditDossierInput,
    output_path: Option<String>,
) -> Result<Vec<u8>, String> {
    export_audit_dossier_pdf_impl(input, output_path)
}
