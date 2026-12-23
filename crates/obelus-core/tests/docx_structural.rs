use std::io::{Cursor, Write};
use std::path::PathBuf;

use obelus_core::contracts::{FindingKind, SCHEMA_VERSION};
use obelus_core::docx::{compare_docx, compare_docx_with_limits, DocxLimits};
use obelus_core::error::CoreError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn read_fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name);
    std::fs::read(path).expect("read fixture bytes")
}

fn build_zip(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for &(name, contents) in entries {
            writer.start_file(name, opts).expect("start zip entry");
            writer.write_all(contents.as_bytes()).expect("write zip entry");
        }
        writer.finish().expect("finish zip");
    }
    buf.into_inner()
}

fn minimal_docx(body: &str, header: &str, author: &str) -> Vec<u8> {
    let doc = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );
    let hdr = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:p><w:r><w:t>{header}</w:t></w:r></w:p></w:hdr>"#
    );
    let core = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:creator>{author}</dc:creator><cp:lastModifiedBy>{author}</cp:lastModifiedBy></cp:coreProperties>"#
    );
    build_zip(&[
        ("word/document.xml", &doc),
        ("word/header1.xml", &hdr),
        ("docProps/core.xml", &core),
    ])
}

#[test]
fn compares_msa_fixture_docx_pair() {
    let final_bytes = read_fixture("msa_v3_final.docx");
    let modified_bytes = read_fixture("msa_v3_modified.docx");

    let report = compare_docx(
        "msa_v3_final.docx",
        &final_bytes,
        "msa_v3_modified.docx",
        &modified_bytes,
    )
    .expect("compare fixture docx pair");

    assert_eq!(report.schema_version, SCHEMA_VERSION);
    assert_eq!(
        report.file_a.sha256,
        "fde66b7c4c3f749328953ec5dd10a31b27058a5cd1613347f720125a24a75d79"
    );
    assert_eq!(
        report.file_b.sha256,
        "cc2b47fef37df0f6735e0cb0ff5ac9dc6280252a82aa8c1cef3c8d44b420b426"
    );

    let docx = report.docx.expect("docx structural diff present");
    assert_eq!(docx.author_a.as_deref(), Some("Alex Mercer (Counsel)"));
    assert_eq!(
        docx.author_b.as_deref(),
        Some("Jordan Vance (Counterparty)")
    );
    assert!(docx.header_footer_identical);
    assert_eq!(docx.unresolved_tracked_changes, 2);
    assert_eq!(docx.sections.len(), 3);

    assert_eq!(docx.sections[0].heading, "1. Engagement Overview");
    assert_eq!(docx.sections[1].heading, "2. Fees and Payment Schedule");
    assert_eq!(docx.sections[2].heading, "3. Intellectual Property Rights");

    assert_eq!(docx.sections[1].table_deltas.len(), 3);
    assert_eq!(docx.sections[1].table_deltas[0].before, "$14,500.00");
    assert_eq!(docx.sections[1].table_deltas[0].after, "$12,500.00");
    assert_eq!(docx.sections[1].table_deltas[1].before, "3.5%");
    assert_eq!(docx.sections[1].table_deltas[1].after, "7.5%");
    assert_eq!(docx.sections[1].table_deltas[2].before, "thirty (30) days");
    assert_eq!(docx.sections[1].table_deltas[2].after, "ninety (90) days");

    assert!(docx.sections[2].before.contains("Client shall retain"));
    assert!(docx.sections[2].after.contains("Client shall not retain"));

    for kind in [
        FindingKind::Date,
        FindingKind::Currency,
        FindingKind::PaymentTerm,
        FindingKind::Percentage,
        FindingKind::NegationFlip,
    ] {
        assert!(
            report.findings.iter().any(|f| f.kind == kind),
            "missing {kind:?} in {:?}",
            report.findings
        );
    }
}

#[test]
fn identical_docx_reports_zero_section_deltas_and_findings() {
    let bytes = read_fixture("msa_v3_final.docx");
    let report = compare_docx("a.docx", &bytes, "b.docx", &bytes).expect("compare identical docx");
    let docx = report.docx.expect("docx metadata");
    assert!(docx.sections.is_empty());
    assert!(docx.header_footer_identical);
    assert_eq!(docx.unresolved_tracked_changes, 0);
    assert!(report.findings.is_empty());
}

#[test]
fn detects_header_diff_and_nested_table_cells() {
    let body_a = r#"
      <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>1. Schedule</w:t></w:r></w:p>
      <w:tbl><w:tr><w:tc>
        <w:p><w:r><w:t>Outer</w:t></w:r></w:p>
        <w:tbl><w:tr><w:tc><w:p><w:r><w:t>$100.00</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
      </w:tc></w:tr></w:tbl>
    "#;
    let body_b = r#"
      <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>1. Schedule</w:t></w:r></w:p>
      <w:tbl><w:tr><w:tc>
        <w:p><w:r><w:t>Outer</w:t></w:r></w:p>
        <w:tbl><w:tr><w:tc><w:p><w:r><w:t>$250.00</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
      </w:tc></w:tr></w:tbl>
    "#;

    let a = minimal_docx(body_a, "Header A", "Alice");
    let b = minimal_docx(body_b, "Header B", "Bob");

    let report = compare_docx("a.docx", &a, "b.docx", &b).expect("compare nested docx");
    let docx = report.docx.expect("docx metadata");
    assert!(!docx.header_footer_identical);
    assert_eq!(docx.sections.len(), 1);
    assert!(docx.sections[0]
        .table_deltas
        .iter()
        .any(|d| d.before == "$100.00" && d.after == "$250.00" && d.table_index == 1));
    assert!(report
        .findings
        .iter()
        .any(|f| f.kind == FindingKind::Currency && f.before == "$100.00" && f.after == "$250.00"));
}

#[test]
fn rejects_corrupt_missing_malformed_and_oversized_archives() {
    let valid = read_fixture("msa_v3_final.docx");

    let err_zip = compare_docx("bad.docx", b"not a zip archive", "ok.docx", &valid).unwrap_err();
    assert!(matches!(err_zip, CoreError::InvalidZip(_)));

    let missing_doc = build_zip(&[("word/other.xml", "<root/>")]);
    let err_missing = compare_docx("miss.docx", &missing_doc, "ok.docx", &valid).unwrap_err();
    assert!(matches!(err_missing, CoreError::MissingEntry("word/document.xml")));

    let malformed = build_zip(&[("word/document.xml", "<w:document><w:body><w:p>")]);
    let err_xml = compare_docx("xml.docx", &malformed, "ok.docx", &valid).unwrap_err();
    assert!(matches!(err_xml, CoreError::MalformedXml { .. }));

    let bomb_body = "A".repeat(4096);
    let bomb = minimal_docx(&format!("<w:p><w:r><w:t>{bomb_body}</w:t></w:r></w:p>"), "H", "A");
    let limits = DocxLimits {
        max_entry_uncompressed_bytes: 512,
        ..DocxLimits::default()
    };
    let err_limit = compare_docx_with_limits("bomb.docx", &bomb, "ok.docx", &valid, limits)
        .unwrap_err();
    assert!(matches!(err_limit, CoreError::ArchiveLimitExceeded { .. }));
}
