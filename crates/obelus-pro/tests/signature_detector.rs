use std::path::PathBuf;

use obelus_core::contracts::FindingKind;
use obelus_pro::deskew::{align_translation, deskew_and_normalize};
use obelus_pro::image::{decode_png_rgba, RgbaImage};
use obelus_pro::signature::detect_signatures_and_stamps;

fn load_fixture(name: &str) -> RgbaImage {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    let bytes = std::fs::read(path).expect("read fixture bytes");
    decode_png_rgba(&bytes).expect("decode fixture PNG")
}

fn fill_rect(img: &mut RgbaImage, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1.min(img.height) {
        for x in x0..x1.min(img.width) {
            let idx = ((y * img.width + x) * 4) as usize;
            img.rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }
}

fn draw_circle_ring(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    radius: f32,
    thickness: f32,
    color: [u8; 4],
) {
    let x0 = (cx - radius - thickness).max(0.0) as u32;
    let y0 = (cy - radius - thickness).max(0.0) as u32;
    let x1 = (cx + radius + thickness).min(img.width as f32) as u32;
    let y1 = (cy + radius + thickness).min(img.height as f32) as u32;
    for y in y0..y1 {
        for x in x0..x1 {
            let dist = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if (dist - radius).abs() <= thickness {
                let idx = ((y * img.width + x) * 4) as usize;
                img.rgba[idx..idx + 4].copy_from_slice(&color);
            }
        }
    }
}

#[test]
fn rejects_rules_checkboxes_and_plain_body_text() {
    let digital = load_fixture("page_digital.png");
    assert!(detect_signatures_and_stamps(1, &digital, &digital).is_empty());

    let blank = RgbaImage::filled(600, 400, [255, 255, 255, 255]).expect("alloc");
    let mut with_rule = blank.clone();
    fill_rect(&mut with_rule, 80, 120, 380, 123, [20, 20, 20, 255]);
    assert!(detect_signatures_and_stamps(1, &blank, &with_rule).is_empty());

    let mut with_checkbox = blank.clone();
    fill_rect(&mut with_checkbox, 80, 120, 106, 123, [20, 20, 20, 255]);
    fill_rect(&mut with_checkbox, 80, 143, 106, 146, [20, 20, 20, 255]);
    fill_rect(&mut with_checkbox, 80, 120, 83, 146, [20, 20, 20, 255]);
    fill_rect(&mut with_checkbox, 103, 120, 106, 146, [20, 20, 20, 255]);
    assert!(detect_signatures_and_stamps(1, &blank, &with_checkbox).is_empty());

    let mut with_text_line = blank.clone();
    fill_rect(&mut with_text_line, 80, 120, 260, 140, [30, 30, 30, 255]);
    assert!(detect_signatures_and_stamps(1, &blank, &with_text_line).is_empty());
}

#[test]
fn detects_synthetic_blue_signature_black_signature_and_red_stamp() {
    let blank = RgbaImage::filled(600, 500, [255, 255, 255, 255]).expect("alloc");

    let mut blue_sig = blank.clone();
    for x in 100..340u32 {
        let wave = ((x as f32 * 0.08).sin() * 22.0) as i32;
        let y = (120 + wave) as u32;
        fill_rect(&mut blue_sig, x, y, x + 3, y + 4, [25, 65, 190, 255]);
    }
    let blue_findings = detect_signatures_and_stamps(1, &blank, &blue_sig);
    assert_eq!(blue_findings.len(), 1);
    assert_eq!(blue_findings[0].kind, FindingKind::SignatureStamp);
    assert!(blue_findings[0].after.contains("signature"));

    let mut black_sig = blank.clone();
    for x in 100..320u32 {
        let wave = ((x as f32 * 0.09).sin() * 28.0) as i32;
        let y = (160 + wave) as u32;
        fill_rect(&mut black_sig, x, y, x + 3, y + 4, [20, 20, 20, 255]);
    }
    let black_findings = detect_signatures_and_stamps(1, &blank, &black_sig);
    assert_eq!(black_findings.len(), 1);
    assert_eq!(black_findings[0].kind, FindingKind::SignatureStamp);

    let mut red_stamp = blank.clone();
    draw_circle_ring(&mut red_stamp, 300.0, 260.0, 72.0, 5.0, [180, 28, 34, 255]);
    fill_rect(&mut red_stamp, 260, 254, 340, 266, [180, 28, 34, 255]);
    let stamp_findings = detect_signatures_and_stamps(1, &blank, &red_stamp);
    assert_eq!(stamp_findings.len(), 1);
    assert_eq!(stamp_findings[0].kind, FindingKind::SignatureStamp);
    assert!(stamp_findings[0].after.contains("stamp"));
}

#[test]
fn detects_signature_and_stamp_on_deskewed_scan_fixture() {
    let digital = load_fixture("page_digital.png");
    let deskewed = deskew_and_normalize(&load_fixture("page_scan_skewed.png")).image;
    let (aligned, _dx, _dy) = align_translation(&digital, &deskewed, 24);

    let findings = detect_signatures_and_stamps(1, &digital, &aligned);
    assert!(
        !findings.is_empty(),
        "expected SignatureStamp findings on scan fixture"
    );
    assert!(
        findings.iter().any(|f| f.after.contains("stamp")),
        "expected wet-ink stamp detection, got {findings:?}"
    );
    assert!(
        findings.iter().any(|f| f.after.contains("signature")),
        "expected handwritten signature detection, got {findings:?}"
    );
    assert!(
        findings
            .iter()
            .all(|f| f.box_b.is_some_and(|r| r.y >= 1100.0)),
        "unexpected false positive above signature block: {findings:?}"
    );
}
