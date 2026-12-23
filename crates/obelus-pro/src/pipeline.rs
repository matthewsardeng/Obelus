//! End-to-end native Scan-vs-Digital comparison pipeline and proof crop extraction.

use obelus_core::contracts::{CriticalFinding, DiffReport, ProofCrop, Rect, SCHEMA_VERSION};
use obelus_core::diff::compare_word_boxes;
use obelus_core::digest::digest_bytes;
use obelus_core::heatmap::{diff_raster_rgba, RasterDiffConfig};

use crate::deskew::{align_translation, deskew_and_normalize};
use crate::error::ProResult;
use crate::image::{decode_png_rgba, encode_png_rgba, RgbaImage};
use crate::ocr::{run_tesseract_ocr, OcrConfig};
use crate::signature::detect_signatures_and_stamps;

/// Runs deskew, illumination normalization, translation alignment, local Tesseract OCR,
/// pixel-delta heatmap synthesis, and Signature & Stamp detection on a PNG page pair.
pub fn compare_scan_vs_digital(
    name_a: &str,
    png_a: &[u8],
    name_b: &str,
    png_b: &[u8],
    ocr_config: &OcrConfig,
) -> ProResult<DiffReport> {
    let img_a = decode_png_rgba(png_a)?;
    let img_b_raw = decode_png_rgba(png_b)?;

    let deskew = deskew_and_normalize(&img_b_raw);
    let (aligned_b, _dx, _dy) = align_translation(&img_a, &deskew.image, 24);

    let mut page_delta =
        diff_raster_rgba(1, img_a.as_frame(), aligned_b.as_frame(), RasterDiffConfig::default())?;
    page_delta.deskew_deg = deskew.deskew_deg;

    let words_a = run_tesseract_ocr(&img_a, 1, ocr_config)?;
    let words_b = run_tesseract_ocr(&aligned_b, 1, ocr_config)?;

    let file_a = digest_bytes(name_a, png_a, 1);
    let file_b = digest_bytes(name_b, png_b, 1);
    let text_report = compare_word_boxes(file_a.clone(), file_b.clone(), &words_a, &words_b);

    let mut findings = text_report.findings;
    findings.extend(detect_signatures_and_stamps(1, &img_a, &aligned_b));
    for (idx, finding) in findings.iter_mut().enumerate() {
        finding.id = format!("f-{:03}", idx + 1);
    }

    Ok(DiffReport {
        schema_version: SCHEMA_VERSION,
        file_a,
        file_b,
        pages: vec![page_delta],
        findings,
        docx: None,
    })
}

fn union_option_rect(a: Option<Rect>, b: Option<Rect>) -> Option<Rect> {
    match (a, b) {
        (Some(ra), Some(rb)) => {
            let min_x = ra.x.min(rb.x);
            let min_y = ra.y.min(rb.y);
            let max_x = (ra.x + ra.w).max(rb.x + rb.w);
            let max_y = (ra.y + ra.h).max(rb.y + rb.h);
            Some(Rect {
                x: min_x,
                y: min_y,
                w: (max_x - min_x).max(0.0),
                h: (max_y - min_y).max(0.0),
            })
        }
        (Some(r), None) | (None, Some(r)) => Some(r),
        (None, None) => None,
    }
}

/// Extracts paired PNG proof crops around each [`CriticalFinding`] that carries bounds.
pub fn extract_proof_crops(
    img_a: &RgbaImage,
    img_b: &RgbaImage,
    findings: &[CriticalFinding],
    padding_px: u32,
) -> ProResult<Vec<ProofCrop>> {
    let mut crops = Vec::new();
    for finding in findings {
        let Some(region) = union_option_rect(finding.box_a, finding.box_b) else {
            continue;
        };
        let crop_a_png = match img_a.crop(region, padding_px) {
            Some(img) => Some(encode_png_rgba(&img)?),
            None => None,
        };
        let crop_b_png = match img_b.crop(region, padding_px) {
            Some(img) => Some(encode_png_rgba(&img)?),
            None => None,
        };
        crops.push(ProofCrop {
            finding_id: finding.id.clone(),
            page: finding.page,
            region,
            crop_a_png,
            crop_b_png,
            caption: format!("{}: {} -> {}", finding.id, finding.before, finding.after),
        });
    }
    Ok(crops)
}
