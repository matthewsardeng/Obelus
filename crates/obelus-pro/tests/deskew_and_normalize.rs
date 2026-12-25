use std::path::PathBuf;

use obelus_pro::deskew::{
    align_translation, deskew_and_normalize, estimate_skew_angle, rotate_image_deg, shift_image,
};
use obelus_pro::image::{decode_png_rgba, RgbaImage};

fn load_fixture(name: &str) -> RgbaImage {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    let bytes = std::fs::read(path).expect("read fixture bytes");
    decode_png_rgba(&bytes).expect("decode fixture PNG")
}

fn synthetic_lines(width: u32, height: u32) -> RgbaImage {
    let mut img = RgbaImage::filled(width, height, [255, 255, 255, 255]).expect("alloc image");
    for line in 0..8 {
        let y0 = 120 + line * 60;
        for y in y0..(y0 + 8) {
            for x in 100..(width - 100) {
                let idx = ((y * width + x) * 4) as usize;
                img.rgba[idx..idx + 4].copy_from_slice(&[20, 20, 20, 255]);
            }
        }
    }
    img
}

#[test]
fn digital_fixture_has_near_zero_skew() {
    let digital = load_fixture("page_digital.png");
    let angle = estimate_skew_angle(&digital);
    assert!(angle.abs() <= 0.4, "expected near-zero skew, got {angle}");
}

#[test]
fn scan_fixture_detects_skew_and_normalizes_vignette() {
    let scan = load_fixture("page_scan_skewed.png");
    let result = deskew_and_normalize(&scan);

    assert!(
        (1.8..=3.0).contains(&result.deskew_deg),
        "expected ~+2.4 deg skew, got {}",
        result.deskew_deg
    );

    let residual = estimate_skew_angle(&result.image);
    assert!(
        residual.abs() <= 0.5,
        "expected residual skew <= 0.5 deg after deskew, got {residual}"
    );

    let corner = result.image.pixel_or_white(20, 20);
    assert!(
        corner[0] >= 240 && corner[1] >= 240 && corner[2] >= 240,
        "expected normalized corner near white, got {corner:?}"
    );
}

#[test]
fn detects_both_positive_and_negative_synthetic_skew() {
    let base = synthetic_lines(640, 720);

    let pos = rotate_image_deg(&base, 3.0);
    let pos_est = estimate_skew_angle(&pos);
    assert!(
        (2.4..=3.6).contains(&pos_est),
        "expected ~+3.0 deg skew, got {pos_est}"
    );

    let neg = rotate_image_deg(&base, -2.5);
    let neg_est = estimate_skew_angle(&neg);
    assert!(
        (-3.1..=-1.9).contains(&neg_est),
        "expected ~-2.5 deg skew, got {neg_est}"
    );
}

#[test]
fn translation_alignment_recovers_small_shift() {
    let reference = synthetic_lines(400, 600);
    let shifted = shift_image(&reference, 10, -6);
    let (_aligned, dx, dy) = align_translation(&reference, &shifted, 20);
    assert!((dx - (-10)).abs() <= 2, "expected dx ~ -10, got {dx}");
    assert!((dy - 6).abs() <= 2, "expected dy ~ 6, got {dy}");
}
