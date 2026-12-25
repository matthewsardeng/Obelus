use std::path::PathBuf;
use std::time::Instant;

use obelus_pro::deskew::deskew_and_normalize;
use obelus_pro::error::ProError;
use obelus_pro::image::{decode_png_rgba, RgbaImage};
use obelus_pro::ocr::{parse_tesseract_tsv, run_tesseract_ocr, OcrConfig};

fn load_fixture(name: &str) -> RgbaImage {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    let bytes = std::fs::read(path).expect("read fixture bytes");
    decode_png_rgba(&bytes).expect("decode fixture PNG")
}

#[test]
fn parses_valid_tsv_and_filters_rows() {
    let tsv = "\
level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext
1\t1\t0\t0\t0\t0\t0\t0\t1240\t1754\t-1\t
5\t1\t1\t1\t1\t1\t100\t200\t80\t20\t92.5\t$14,500.00
5\t1\t1\t1\t1\t2\t190\t200\t40\t20\t-1\tskip
5\t1\t1\t1\t1\t3\t240\t200\t40\t20\t40.0\tlow
5\t1\t1\t1\t1\t4\t290\t200\t40\t20\t85.0\t   
";

    let words = parse_tesseract_tsv(tsv, 2, 0.5).expect("parse TSV");
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].text, "$14,500.00");
    assert_eq!(words[0].page, 2);
    assert_eq!((words[0].x, words[0].y, words[0].w, words[0].h), (100.0, 200.0, 80.0, 20.0));
    assert!((words[0].confidence - 0.925).abs() < 1e-4);
}

#[test]
fn rejects_malformed_tsv_header() {
    let err = parse_tesseract_tsv("not\ta\ttsv\n", 1, 0.0).unwrap_err();
    assert!(matches!(err, ProError::MalformedTsv(_)));
}

#[test]
fn missing_tesseract_binary_returns_typed_error() {
    let img = RgbaImage::filled(32, 32, [255, 255, 255, 255]).expect("alloc image");
    let config = OcrConfig {
        binary: "obelus-nonexistent-tesseract-bin".to_string(),
        ..OcrConfig::default()
    };
    let err = run_tesseract_ocr(&img, 1, &config).unwrap_err();
    assert!(matches!(err, ProError::TesseractUnavailable(_)));
}

#[cfg(unix)]
#[test]
fn ocr_subprocess_timeout_kills_slow_process() {
    let img = RgbaImage::filled(32, 32, [255, 255, 255, 255]).expect("alloc image");
    let dir = tempfile::Builder::new()
        .prefix("obelus-slow-ocr-")
        .tempdir()
        .expect("create temp dir");
    let script_path = dir.path().join("slow.sh");
    std::fs::write(&script_path, "#!/bin/sh\nexec sleep 5\n").expect("write script");
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o755))
        .expect("chmod script");

    let config = OcrConfig {
        binary: script_path.to_string_lossy().into_owned(),
        timeout_ms: 80,
        ..OcrConfig::default()
    };
    let start = Instant::now();
    let err = run_tesseract_ocr(&img, 1, &config).unwrap_err();
    assert!(matches!(err, ProError::OcrTimeout { timeout_ms: 80 }));
    assert!(start.elapsed().as_millis() < 2000);
}

#[test]
fn runs_local_tesseract_on_digital_and_deskewed_scan_fixtures() {
    let digital = load_fixture("page_digital.png");
    let scan_deskewed = deskew_and_normalize(&load_fixture("page_scan_skewed.png")).image;
    let config = OcrConfig::default();

    let t0 = Instant::now();
    let words_a = run_tesseract_ocr(&digital, 1, &config).expect("ocr digital fixture");
    let elapsed_a = t0.elapsed();

    let t1 = Instant::now();
    let words_b = run_tesseract_ocr(&scan_deskewed, 1, &config).expect("ocr scan fixture");
    let elapsed_b = t1.elapsed();

    assert!(elapsed_a.as_secs_f32() < 5.0, "digital OCR took {elapsed_a:?}");
    assert!(elapsed_b.as_secs_f32() < 5.0, "scan OCR took {elapsed_b:?}");

    let text_a: String = words_a.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
    let text_b: String = words_b.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");

    for token in ["$14,500.00", "March", "retain"] {
        assert!(text_a.contains(token), "digital OCR missing {token:?}: {text_a}");
    }
    for token in ["$12,500.00", "June", "not"] {
        assert!(text_b.contains(token), "scan OCR missing {token:?}: {text_b}");
    }
}
