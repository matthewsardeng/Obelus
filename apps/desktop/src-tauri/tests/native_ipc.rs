use std::path::PathBuf;

use obelus_core::contracts::{AuditDossierInput, FindingKind, SCHEMA_VERSION};
use obelus_desktop_lib::commands::{
    compare_files_native_impl, detect_signatures_and_stamps_impl, export_audit_dossier_pdf_impl,
    register_dropped_paths_impl,
};
use obelus_desktop_lib::security::{
    canonicalize_input_path, read_allowed_file, validate_export_path, SelectedPathsState,
};

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../fixtures")
        .join(name)
        .canonicalize()
        .expect("resolve fixture path")
}

#[test]
fn rejects_traversal_nul_disallowed_ext_unselected_and_oversized_paths() {
    assert!(canonicalize_input_path("../fixtures/msa_v3_final.docx").is_err());
    assert!(canonicalize_input_path("bad\0path.docx").is_err());
    assert!(canonicalize_input_path("/etc/passwd").is_err());
    assert!(validate_export_path("/tmp/../escape.pdf").is_err());
    assert!(validate_export_path("/tmp/report.exe").is_err());

    let state = SelectedPathsState::default();
    let docx_a = fixture_path("msa_v3_final.docx");
    let err_unselected = read_allowed_file(&docx_a.to_string_lossy(), &state, 50 * 1024 * 1024);
    assert!(err_unselected.is_err());

    register_dropped_paths_impl(vec![docx_a.to_string_lossy().into_owned()], &state)
        .expect("register fixture");
    let err_size = read_allowed_file(&docx_a.to_string_lossy(), &state, 64);
    assert!(err_size.is_err());
}

#[test]
fn native_docx_and_scan_commands_emit_verified_reports_and_pdf_dossier() {
    let state = SelectedPathsState::default();
    let docx_a = fixture_path("msa_v3_final.docx").to_string_lossy().into_owned();
    let docx_b = fixture_path("msa_v3_modified.docx").to_string_lossy().into_owned();
    let png_a = fixture_path("page_digital.png").to_string_lossy().into_owned();
    let png_b = fixture_path("page_scan_skewed.png").to_string_lossy().into_owned();

    register_dropped_paths_impl(
        vec![docx_a.clone(), docx_b.clone(), png_a.clone(), png_b.clone()],
        &state,
    )
    .expect("register all fixture paths");

    let docx_report =
        compare_files_native_impl(&docx_a, &docx_b, &state).expect("native DOCX compare");
    assert_eq!(docx_report.schema_version, SCHEMA_VERSION);
    let docx = docx_report.docx.expect("docx metadata");
    assert_eq!(docx.author_a.as_deref(), Some("Alex Mercer (Counsel)"));
    assert_eq!(docx.author_b.as_deref(), Some("Jordan Vance (Counterparty)"));
    assert_eq!(docx.unresolved_tracked_changes, 2);

    let marks = detect_signatures_and_stamps_impl(1, &png_a, &png_b, &state)
        .expect("native signature and stamp detection");
    assert!(marks.iter().any(|m| m.kind == FindingKind::SignatureStamp));
    assert!(marks.iter().any(|m| m.after.contains("stamp")));

    let scan_report =
        compare_files_native_impl(&png_a, &png_b, &state).expect("native scan compare");
    assert!((1.8..=3.0).contains(&scan_report.pages[0].deskew_deg));
    assert!(scan_report
        .findings
        .iter()
        .any(|f| f.kind == FindingKind::SignatureStamp));

    let temp_dir = tempfile::tempdir().expect("tempdir");
    let out_pdf = temp_dir.path().join("obelus-dossier.pdf");
    let dossier_input = AuditDossierInput {
        report: scan_report.clone(),
        generated_at: "2026-12-25T10:55:00Z".to_string(),
        dossier_id: "OBL-DESKTOP-001".to_string(),
        proof_crops: Vec::new(),
    };
    let pdf_bytes = export_audit_dossier_pdf_impl(
        dossier_input,
        Some(out_pdf.to_string_lossy().into_owned()),
    )
    .expect("export PDF dossier");

    assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    let written = std::fs::read(&out_pdf).expect("read exported PDF");
    assert_eq!(written, pdf_bytes);
    let pdf_text = String::from_utf8_lossy(&written);
    assert!(pdf_text.contains(&scan_report.file_a.sha256));
    assert!(pdf_text.contains(&scan_report.file_b.sha256));
}
