//! `wasm-bindgen` entry points exposing `obelus-core` to `apps/web`.

use wasm_bindgen::prelude::*;

use crate::diff::{compare_word_boxes, WordBoxCompareRequest};
use crate::digest::digest_bytes;
use crate::docx::compare_docx;
use crate::error::{CoreError, CoreResult};
use crate::heatmap::{diff_raster_rgba, RasterDiffConfig, RasterFrame};

fn to_js_error(err: CoreError) -> JsValue {
    JsValue::from_str(&err.to_string())
}

fn serialize_json<T: serde::Serialize>(value: &T) -> CoreResult<String> {
    serde_json::to_string(value).map_err(|e| CoreError::Json(e.to_string()))
}

/// Computes a JSON-encoded [`crate::contracts::FileDigest`] for raw document bytes.
#[wasm_bindgen]
pub fn digest_bytes_json(name: &str, bytes: &[u8], page_count: u32) -> Result<String, JsValue> {
    let digest = digest_bytes(name, bytes, page_count);
    serialize_json(&digest).map_err(to_js_error)
}

/// Compares two sets of word bounding boxes serialized as [`WordBoxCompareRequest`] JSON.
#[wasm_bindgen]
pub fn compare_word_boxes_json(request_json: &str) -> Result<String, JsValue> {
    let req: WordBoxCompareRequest = serde_json::from_str(request_json)
        .map_err(|e| to_js_error(CoreError::Json(e.to_string())))?;
    let report = compare_word_boxes(req.file_a, req.file_b, &req.boxes_a, &req.boxes_b);
    serialize_json(&report).map_err(to_js_error)
}

/// Compares two DOCX OOXML byte buffers in pure Rust and returns a [`crate::contracts::DiffReport`] JSON string.
#[wasm_bindgen]
pub fn compare_docx_bytes(
    name_a: &str,
    bytes_a: &[u8],
    name_b: &str,
    bytes_b: &[u8],
) -> Result<String, JsValue> {
    let report = compare_docx(name_a, bytes_a, name_b, bytes_b).map_err(to_js_error)?;
    serialize_json(&report).map_err(to_js_error)
}

/// Computes pixel-delta boxes and an RGBA heatmap PNG for two rasterized pages.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn diff_raster_rgba_json(
    page: u32,
    width_a: u32,
    height_a: u32,
    rgba_a: &[u8],
    width_b: u32,
    height_b: u32,
    rgba_b: &[u8],
) -> Result<String, JsValue> {
    let delta = diff_raster_rgba(
        page,
        RasterFrame {
            width: width_a,
            height: height_a,
            rgba: rgba_a,
        },
        RasterFrame {
            width: width_b,
            height: height_b,
            rgba: rgba_b,
        },
        RasterDiffConfig::default(),
    )
    .map_err(to_js_error)?;
    serialize_json(&delta).map_err(to_js_error)
}
