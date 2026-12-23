use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use obelus_core::contracts::{FindingKind, WordBox, SCHEMA_VERSION};
use obelus_core::diff::compare_word_boxes;
use obelus_core::digest::digest_bytes;
use obelus_core::error::CoreError;
use obelus_core::heatmap::{diff_raster_rgba, RasterDiffConfig, RasterFrame};

const PNG_SIGNATURE: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

fn line_boxes(page: u32, y: f32, text: &str) -> Vec<WordBox> {
    let mut x = 20.0_f32;
    text.split_whitespace()
        .map(|tok| {
            let w = (tok.len() as f32) * 7.5;
            let b = WordBox {
                text: tok.to_string(),
                page,
                x,
                y,
                w,
                h: 12.0,
                confidence: 0.99,
            };
            x += w + 6.0;
            b
        })
        .collect()
}

fn solid_rgba(width: u32, height: u32, color: [u8; 4]) -> Vec<u8> {
    let mut buf = Vec::with_capacity((width * height * 4) as usize);
    for _ in 0..(width * height) {
        buf.extend_from_slice(&color);
    }
    buf
}

fn paint_rect(buf: &mut [u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32, color: [u8; 4]) {
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y * width + x) * 4) as usize;
            buf[idx..idx + 4].copy_from_slice(&color);
        }
    }
}

fn decode_png_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(bytes);
    let mut reader = decoder.read_info().expect("decode PNG header");
    let mut out = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut out).expect("decode PNG frame");
    out.truncate(info.buffer_size());
    (info.width, info.height, out)
}

#[test]
fn identical_word_boxes_produce_zero_changes_and_findings() {
    let boxes = line_boxes(1, 100.0, "Client shall retain $14,500.00 due March 15, 2026.");
    let report = compare_word_boxes(
        digest_bytes("a.pdf", b"a", 1),
        digest_bytes("b.pdf", b"b", 1),
        &boxes,
        &boxes,
    );

    assert_eq!(report.schema_version, SCHEMA_VERSION);
    assert!(report.docx.is_none());
    assert_eq!(report.pages.len(), 1);
    assert_eq!(report.pages[0].change_count, 0);
    assert!(report.pages[0].removed_boxes.is_empty());
    assert!(report.pages[0].added_boxes.is_empty());
    assert!(report.findings.is_empty());
}

#[test]
fn multi_page_word_box_diff_surfaces_all_radar_categories_with_boxes() {
    let mut a = line_boxes(1, 80.0, "Effective March 15, 2026 for services.");
    a.extend(line_boxes(
        1,
        120.0,
        "Fee $14,500.00 due Net thirty (30) days at 3.5% cap.",
    ));
    a.extend(line_boxes(2, 80.0, "Client shall retain exclusive ownership."));

    let mut b = line_boxes(1, 80.0, "Effective June 30, 2026 for services.");
    b.extend(line_boxes(
        1,
        120.0,
        "Fee $12,500.00 due Net ninety (90) days at 7.5% cap.",
    ));
    b.extend(line_boxes(
        2,
        80.0,
        "Client shall not retain exclusive ownership.",
    ));

    let report = compare_word_boxes(
        digest_bytes("a.pdf", b"a", 2),
        digest_bytes("b.pdf", b"b", 2),
        &a,
        &b,
    );

    assert_eq!(report.pages.len(), 2);
    assert!(report.pages[0].change_count > 0);
    assert!(report.pages[1].change_count > 0);
    assert!(!report.pages[0].removed_boxes.is_empty());
    assert!(!report.pages[0].added_boxes.is_empty());
    assert!(!report.pages[1].added_boxes.is_empty());

    for kind in [
        FindingKind::Date,
        FindingKind::Currency,
        FindingKind::PaymentTerm,
        FindingKind::Percentage,
        FindingKind::NegationFlip,
    ] {
        let found = report.findings.iter().find(|f| f.kind == kind);
        assert!(found.is_some(), "missing {kind:?} in {:?}", report.findings);
        let finding = found.unwrap();
        assert!(
            finding.box_a.is_some() || finding.box_b.is_some(),
            "expected coordinate box on {finding:?}"
        );
    }
}

#[test]
fn empty_and_nan_word_boxes_do_not_panic() {
    let empty_report = compare_word_boxes(
        digest_bytes("a.pdf", b"", 0),
        digest_bytes("b.pdf", b"", 0),
        &[],
        &[],
    );
    assert!(empty_report.pages.is_empty());
    assert!(empty_report.findings.is_empty());

    let nan_a = vec![WordBox {
        text: "alpha".to_string(),
        page: 1,
        x: f32::NAN,
        y: f32::NAN,
        w: 10.0,
        h: 10.0,
        confidence: 1.0,
    }];
    let nan_b = vec![WordBox {
        text: "beta".to_string(),
        page: 1,
        x: 0.0,
        y: 0.0,
        w: 10.0,
        h: 10.0,
        confidence: 1.0,
    }];
    let nan_report = compare_word_boxes(
        digest_bytes("a.pdf", b"a", 1),
        digest_bytes("b.pdf", b"b", 1),
        &nan_a,
        &nan_b,
    );
    assert_eq!(nan_report.pages[0].change_count, 1);
}

#[test]
fn identical_raster_frames_produce_valid_empty_heatmap() {
    let buf = solid_rgba(32, 32, [255, 255, 255, 255]);
    let delta = diff_raster_rgba(
        1,
        RasterFrame {
            width: 32,
            height: 32,
            rgba: &buf,
        },
        RasterFrame {
            width: 32,
            height: 32,
            rgba: &buf,
        },
        RasterDiffConfig::default(),
    )
    .expect("diff identical frames");

    assert_eq!(delta.page, 1);
    assert_eq!(delta.change_count, 0);
    assert!(delta.removed_boxes.is_empty());
    assert!(delta.added_boxes.is_empty());

    let png_bytes = delta.heatmap_png.expect("heatmap PNG bytes");
    assert!(png_bytes.starts_with(PNG_SIGNATURE));
    let (w, h, rgba) = decode_png_rgba(&png_bytes);
    assert_eq!((w, h), (32, 32));
    assert!(rgba.iter().all(|&b| b == 0));
}

#[test]
fn modified_raster_region_produces_crimson_removed_and_teal_added_pixels() {
    let mut a = solid_rgba(64, 64, [255, 255, 255, 255]);
    let mut b = solid_rgba(64, 64, [255, 255, 255, 255]);
    paint_rect(&mut a, 64, 8, 8, 24, 24, [16, 16, 16, 255]);
    paint_rect(&mut b, 64, 40, 40, 56, 56, [16, 16, 16, 255]);

    let delta = diff_raster_rgba(
        1,
        RasterFrame {
            width: 64,
            height: 64,
            rgba: &a,
        },
        RasterFrame {
            width: 64,
            height: 64,
            rgba: &b,
        },
        RasterDiffConfig::default(),
    )
    .expect("diff modified frames");

    assert_eq!(delta.change_count, 2);
    assert_eq!(delta.removed_boxes.len(), 1);
    assert_eq!(delta.added_boxes.len(), 1);
    assert_eq!(delta.removed_boxes[0].x, 8.0);
    assert_eq!(delta.added_boxes[0].x, 40.0);

    let png_bytes = delta.heatmap_png.expect("heatmap PNG bytes");
    let (_, _, rgba) = decode_png_rgba(&png_bytes);
    let removed_px = &rgba[((12 * 64 + 12) * 4) as usize..((12 * 64 + 12) * 4 + 4) as usize];
    let added_px = &rgba[((44 * 64 + 44) * 4) as usize..((44 * 64 + 44) * 4 + 4) as usize];
    assert!(removed_px[0] > removed_px[2] && removed_px[3] > 0);
    assert!(added_px[1] > added_px[0] && added_px[3] > 0);
}

#[test]
fn mismatched_dpi_and_aspect_ratio_are_handled_safely() {
    let mut a = solid_rgba(64, 64, [255, 255, 255, 255]);
    let mut b = solid_rgba(128, 128, [255, 255, 255, 255]);
    paint_rect(&mut a, 64, 16, 16, 32, 32, [0, 0, 0, 255]);
    paint_rect(&mut b, 128, 32, 32, 64, 64, [0, 0, 0, 255]);

    let same_aspect = diff_raster_rgba(
        1,
        RasterFrame {
            width: 64,
            height: 64,
            rgba: &a,
        },
        RasterFrame {
            width: 128,
            height: 128,
            rgba: &b,
        },
        RasterDiffConfig::default(),
    )
    .expect("diff same-aspect DPI mismatch");
    assert_eq!(same_aspect.change_count, 0);

    let mut tall_b = solid_rgba(64, 96, [255, 255, 255, 255]);
    paint_rect(&mut tall_b, 64, 16, 16, 32, 32, [0, 0, 0, 255]);
    paint_rect(&mut tall_b, 64, 16, 72, 48, 88, [0, 0, 0, 255]);
    let diff_aspect = diff_raster_rgba(
        1,
        RasterFrame {
            width: 64,
            height: 64,
            rgba: &a,
        },
        RasterFrame {
            width: 64,
            height: 96,
            rgba: &tall_b,
        },
        RasterDiffConfig::default(),
    )
    .expect("diff mismatched aspect ratio");
    assert_eq!(diff_aspect.added_boxes.len(), 1);
    assert!(diff_aspect.added_boxes[0].y >= 70.0);
}

#[test]
fn invalid_raster_inputs_return_typed_errors() {
    let err_zero = diff_raster_rgba(
        1,
        RasterFrame {
            width: 0,
            height: 10,
            rgba: &[],
        },
        RasterFrame {
            width: 0,
            height: 10,
            rgba: &[],
        },
        RasterDiffConfig::default(),
    )
    .unwrap_err();
    assert!(matches!(err_zero, CoreError::InvalidRaster { .. }));

    let err_len = diff_raster_rgba(
        1,
        RasterFrame {
            width: 4,
            height: 4,
            rgba: &[0u8; 12],
        },
        RasterFrame {
            width: 4,
            height: 4,
            rgba: &[0u8; 64],
        },
        RasterDiffConfig::default(),
    )
    .unwrap_err();
    assert!(matches!(err_len, CoreError::InvalidRaster { .. }));
}

#[test]
fn fixture_page_digital_patch_is_localized_in_heatmap() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/page_digital.png");
    let file = File::open(&path).expect("open page_digital.png fixture");
    let decoder = png::Decoder::new(BufReader::new(file));
    let mut reader = decoder.read_info().expect("read fixture PNG info");
    let mut raw = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).expect("decode fixture PNG");
    raw.truncate(info.buffer_size());

    let rgba_a = match info.color_type {
        png::ColorType::Rgba => raw,
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in raw.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        other => panic!("unexpected fixture PNG color type: {other:?}"),
    };

    let mut rgba_b = rgba_a.clone();
    paint_rect(&mut rgba_b, info.width, 100, 120, 180, 160, [20, 20, 20, 255]);

    let delta = diff_raster_rgba(
        1,
        RasterFrame {
            width: info.width,
            height: info.height,
            rgba: &rgba_a,
        },
        RasterFrame {
            width: info.width,
            height: info.height,
            rgba: &rgba_b,
        },
        RasterDiffConfig::default(),
    )
    .expect("diff fixture page");

    assert!(delta.change_count >= 1);
    assert!(delta
        .added_boxes
        .iter()
        .any(|b| b.x <= 105.0 && b.y <= 125.0 && b.x + b.w >= 175.0 && b.y + b.h >= 155.0));
    let png_bytes = delta.heatmap_png.expect("heatmap PNG");
    assert!(png_bytes.starts_with(PNG_SIGNATURE));
}
