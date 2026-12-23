use std::path::PathBuf;

use obelus_core::contracts::{AuditDossierInput, FindingKind, SCHEMA_VERSION};
use obelus_pro::deskew::{align_translation, deskew_and_normalize};
use obelus_pro::dossier::{render_dossier_html, render_dossier_pdf};
use obelus_pro::image::decode_png_rgba;
use obelus_pro::ocr::OcrConfig;
use obelus_pro::pipeline::{compare_scan_vs_digital, extract_proof_crops};

fn read_fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    std::fs::read(path).expect("read fixture bytes")
}

#[test]
fn end_to_end_scan_vs_digital_and_dossier_export() {
    let digital_bytes = read_fixture("page_digital.png");
    let scan_bytes = read_fixture("page_scan_skewed.png");

    let report = compare_scan_vs_digital(
        "page_digital.png",
        &digital_bytes,
        "page_scan_skewed.png",
        &scan_bytes,
        &OcrConfig::default(),
    )
    .expect("compare scan vs digital");

    assert_eq!(report.schema_version, SCHEMA_VERSION);
    assert_eq!(
        report.file_a.sha256,
        "37a23793b3b36f7cd95658db41f616e2d04eb23ec3fa819d0f01b1df7c0f0e70"
    );
    assert_eq!(
        report.file_b.sha256,
        "1954f6d385356051d042904939fa228ac86c28f58816498c84eb1e9b539e8443"
    );
    assert_eq!(report.pages.len(), 1);
    assert!((1.8..=3.0).contains(&report.pages[0].deskew_deg));
    assert!(report.pages[0]
        .heatmap_png
        .as_ref()
        .is_some_and(|p| p.starts_with(b"\x89PNG\r\n\x1a\n")));

    for kind in [
        FindingKind::Currency,
        FindingKind::Date,
        FindingKind::Percentage,
        FindingKind::NegationFlip,
        FindingKind::SignatureStamp,
    ] {
        assert!(
            report.findings.iter().any(|f| f.kind == kind),
            "missing {kind:?} in {:?}",
            report.findings
        );
    }

    let img_a = decode_png_rgba(&digital_bytes).expect("decode digital");
    let deskewed = deskew_and_normalize(&decode_png_rgba(&scan_bytes).expect("decode scan"));
    let (aligned_b, _, _) = align_translation(&img_a, &deskewed.image, 24);
    let crops = extract_proof_crops(&img_a, &aligned_b, &report.findings, 12).expect("extract crops");
    assert!(!crops.is_empty());

    let dossier_input = AuditDossierInput {
        report: report.clone(),
        generated_at: "2026-12-23T12:00:00Z".to_string(),
        dossier_id: "OBL-2026-0042".to_string(),
        proof_crops: crops,
    };

    let html = render_dossier_html(&dossier_input);
    assert!(html.starts_with("<!doctype html>"));
    assert!(html.contains("@page { size: A4; margin: 0; }"));
    assert!(html.contains("794px"));
    assert!(html.contains("-webkit-print-color-adjust: exact"));
    assert!(html.contains("fill-rule=\"evenodd\""));
    assert!(html.contains("#0F172A"));
    assert!(html.contains("data:image/png;base64,"));
    assert!(html.contains(&report.file_a.sha256));
    assert!(html.contains(&report.file_b.sha256));
    assert!(!html.contains("src=\"http") && !html.contains("href=\"http") && !html.contains("url(http"));

    let pdf = render_dossier_pdf(&dossier_input).expect("render PDF dossier");
    assert!(pdf.starts_with(b"%PDF-1.4"));
    let pdf_str = String::from_utf8_lossy(&pdf);
    assert!(pdf_str.contains("xref"));
    assert!(pdf_str.contains("trailer"));
    assert!(pdf_str.contains("startxref"));
    assert!(pdf_str.contains("%%EOF"));
    assert!(pdf_str.contains(&report.file_a.sha256));
    assert!(pdf_str.contains(&report.file_b.sha256));
    assert!(pdf_str.contains("OBL-2026-0042"));
}

#[test]
fn dossier_html_escapes_untrusted_text_against_xss() {
    let digital_bytes = read_fixture("page_digital.png");
    let report = obelus_core::diff::compare_word_boxes(
        obelus_core::digest::digest_bytes("<script>alert(1)</script>.pdf", &digital_bytes, 1),
        obelus_core::digest::digest_bytes("b\"&'>.pdf", b"b", 1),
        &[],
        &[],
    );
    let mut poisoned = report;
    poisoned.findings.push(obelus_core::contracts::CriticalFinding {
        id: "f-xss".to_string(),
        kind: FindingKind::Currency,
        page: 1,
        section: Some("\"><img src=x onerror=alert(1)>".to_string()),
        before: "<script>evil()</script>".to_string(),
        after: "Tom & Jerry (100%)".to_string(),
        note: "Test note".to_string(),
        box_a: None,
        box_b: None,
    });

    let input = AuditDossierInput {
        report: poisoned,
        generated_at: "2026-12-23T12:00:00Z".to_string(),
        dossier_id: "ID-<script>x</script>".to_string(),
        proof_crops: Vec::new(),
    };

    let html = render_dossier_html(&input);
    assert!(!html.contains("<script>"));
    assert!(!html.contains("<img src=x"));
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;.pdf"));
    assert!(html.contains("&lt;script&gt;evil()&lt;/script&gt;"));
    assert!(html.contains("&quot;&gt;&lt;img src=x onerror=alert(1)&gt;"));
    assert!(html.contains("Tom &amp; Jerry"));

    let pdf = render_dossier_pdf(&input).expect("render PDF with special chars");
    let pdf_str = String::from_utf8_lossy(&pdf);
    assert!(pdf_str.contains(r"\(100%\)"));
    assert!(pdf_str.contains("%%EOF"));
}
