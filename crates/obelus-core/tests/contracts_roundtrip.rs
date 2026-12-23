use obelus_core::contracts::{
    AuditDossierInput, CriticalFinding, DiffReport, DocxSectionDelta, DocxStructuralDiff,
    DocxTableCellDelta, FileDigest, FindingKind, PageDelta, ProofCrop, Rect, WordBox,
    SCHEMA_VERSION,
};
use obelus_core::digest::{digest_bytes, sha256_hex};
use serde_json::{json, Value};

fn assert_exact_keys(value: &Value, expected: &[&str]) {
    let obj = value.as_object().expect("expected JSON object");
    let mut actual: Vec<&str> = obj.keys().map(String::as_str).collect();
    actual.sort_unstable();
    let mut wanted = expected.to_vec();
    wanted.sort_unstable();
    assert_eq!(actual, wanted);
}

#[test]
fn schema_version_is_one() {
    assert_eq!(SCHEMA_VERSION, 1);
}

#[test]
fn sha256_matches_nist_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn digest_bytes_populates_file_digest() {
    let digest = digest_bytes("msa_v3_final.docx", b"abc", 2);
    assert_eq!(digest.name, "msa_v3_final.docx");
    assert_eq!(
        digest.sha256,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(digest.byte_len, 3);
    assert_eq!(digest.page_count, 2);
}

#[test]
fn finding_kind_serializes_snake_case() {
    let cases = [
        (FindingKind::Currency, "currency"),
        (FindingKind::PaymentTerm, "payment_term"),
        (FindingKind::Date, "date"),
        (FindingKind::Percentage, "percentage"),
        (FindingKind::NegationFlip, "negation_flip"),
        (FindingKind::SignatureStamp, "signature_stamp"),
    ];
    for (variant, expected) in cases {
        let encoded = serde_json::to_value(variant).expect("serialize FindingKind");
        assert_eq!(encoded, json!(expected));
        let decoded: FindingKind = serde_json::from_value(encoded).expect("deserialize FindingKind");
        assert_eq!(decoded, variant);
    }
}

#[test]
fn all_frozen_contracts_roundtrip_with_stable_field_names() {
    let rect = Rect {
        x: 10.5,
        y: 20.0,
        w: 120.0,
        h: 18.5,
    };
    let word = WordBox {
        text: "$14,500.00".to_string(),
        page: 1,
        x: 10.5,
        y: 20.0,
        w: 120.0,
        h: 18.5,
        confidence: 0.99,
    };
    assert_eq!(word.rect(), rect);

    let file_a = FileDigest {
        name: "msa_v3_final.docx".to_string(),
        sha256: sha256_hex(b"final"),
        byte_len: 5,
        page_count: 1,
    };
    let file_b = FileDigest {
        name: "msa_v3_modified.docx".to_string(),
        sha256: sha256_hex(b"modified"),
        byte_len: 8,
        page_count: 1,
    };
    let finding = CriticalFinding {
        id: "f-001".to_string(),
        kind: FindingKind::Currency,
        page: 1,
        section: Some("Section 3. Fees".to_string()),
        before: "$14,500.00".to_string(),
        after: "$12,500.00".to_string(),
        note: "Monthly retainer reduced".to_string(),
        box_a: Some(rect),
        box_b: Some(rect),
    };
    let page = PageDelta {
        page: 1,
        deskew_deg: 2.4,
        change_count: 1,
        removed_boxes: vec![rect],
        added_boxes: vec![rect],
        heatmap_png: Some(vec![137, 80, 78, 71]),
    };
    let cell = DocxTableCellDelta {
        table_index: 0,
        row: 1,
        col: 2,
        before: "$14,500.00".to_string(),
        after: "$12,500.00".to_string(),
    };
    let section = DocxSectionDelta {
        heading: "3. Fees and Payment".to_string(),
        index: 2,
        before: "Net thirty (30) days".to_string(),
        after: "Net ninety (90) days".to_string(),
        table_deltas: vec![cell.clone()],
    };
    let docx = DocxStructuralDiff {
        author_a: Some("Alex Mercer".to_string()),
        author_b: Some("Jordan Vance".to_string()),
        unresolved_tracked_changes: 1,
        sections: vec![section.clone()],
        header_footer_identical: true,
    };
    let report = DiffReport {
        schema_version: SCHEMA_VERSION,
        file_a: file_a.clone(),
        file_b: file_b.clone(),
        pages: vec![page.clone()],
        findings: vec![finding.clone()],
        docx: Some(docx.clone()),
    };
    let crop = ProofCrop {
        finding_id: "f-001".to_string(),
        page: 1,
        region: rect,
        crop_a_png: Some(vec![1, 2, 3]),
        crop_b_png: Some(vec![4, 5, 6]),
        caption: "Fee change in Section 3".to_string(),
    };
    let dossier = AuditDossierInput {
        report: report.clone(),
        generated_at: "2026-01-15T12:00:00Z".to_string(),
        dossier_id: "OBL-2026-0001".to_string(),
        proof_crops: vec![crop.clone()],
    };

    assert_exact_keys(
        &serde_json::to_value(&file_a).unwrap(),
        &["name", "sha256", "byte_len", "page_count"],
    );
    assert_exact_keys(
        &serde_json::to_value(rect).unwrap(),
        &["x", "y", "w", "h"],
    );
    assert_exact_keys(
        &serde_json::to_value(&word).unwrap(),
        &["text", "page", "x", "y", "w", "h", "confidence"],
    );
    assert_exact_keys(
        &serde_json::to_value(&finding).unwrap(),
        &[
            "id", "kind", "page", "section", "before", "after", "note", "box_a", "box_b",
        ],
    );
    assert_exact_keys(
        &serde_json::to_value(&page).unwrap(),
        &[
            "page",
            "deskew_deg",
            "change_count",
            "removed_boxes",
            "added_boxes",
            "heatmap_png",
        ],
    );
    assert_exact_keys(
        &serde_json::to_value(&cell).unwrap(),
        &["table_index", "row", "col", "before", "after"],
    );
    assert_exact_keys(
        &serde_json::to_value(&section).unwrap(),
        &["heading", "index", "before", "after", "table_deltas"],
    );
    assert_exact_keys(
        &serde_json::to_value(&docx).unwrap(),
        &[
            "author_a",
            "author_b",
            "unresolved_tracked_changes",
            "sections",
            "header_footer_identical",
        ],
    );
    assert_exact_keys(
        &serde_json::to_value(&report).unwrap(),
        &[
            "schema_version",
            "file_a",
            "file_b",
            "pages",
            "findings",
            "docx",
        ],
    );
    assert_exact_keys(
        &serde_json::to_value(&crop).unwrap(),
        &[
            "finding_id",
            "page",
            "region",
            "crop_a_png",
            "crop_b_png",
            "caption",
        ],
    );
    assert_exact_keys(
        &serde_json::to_value(&dossier).unwrap(),
        &["report", "generated_at", "dossier_id", "proof_crops"],
    );

    let dossier_json = serde_json::to_string(&dossier).expect("serialize AuditDossierInput");
    let decoded: AuditDossierInput =
        serde_json::from_str(&dossier_json).expect("deserialize AuditDossierInput");
    assert_eq!(decoded, dossier);
    assert_eq!(decoded.report.schema_version, SCHEMA_VERSION);

    let word_decoded: WordBox =
        serde_json::from_str(&serde_json::to_string(&word).unwrap()).unwrap();
    assert_eq!(word_decoded, word);
}
