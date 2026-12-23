use obelus_core::contracts::FindingKind;
use obelus_core::radar::{analyze_changes, TextChangeContext};

fn change(before: &str, after: &str) -> TextChangeContext {
    TextChangeContext {
        page: 1,
        section: Some("Section 1".to_string()),
        before: before.to_string(),
        after: after.to_string(),
        box_a: None,
        box_b: None,
    }
}

#[test]
fn detects_currency_changes_across_symbols_and_codes() {
    let cases = [
        ("Monthly retainer of $14,500.00.", "Monthly retainer of $12,500.00.", "$14,500.00", "$12,500.00"),
        ("Deposit €5,000.00 due.", "Deposit €6,250.00 due.", "€5,000.00", "€6,250.00"),
        ("Fee £1,200 applies.", "Fee £1,800 applies.", "£1,200", "£1,800"),
        ("Total ₱45,000.00 billed.", "Total ₱60,000.00 billed.", "₱45,000.00", "₱60,000.00"),
        ("Cap USD 10,000 per year.", "Cap USD 12,000 per year.", "USD 10,000", "USD 12,000"),
    ];

    for (before, after, exp_before, exp_after) in cases {
        let findings = analyze_changes(&[change(before, after)]);
        assert!(
            findings.iter().any(|f| f.kind == FindingKind::Currency
                && f.before == exp_before
                && f.after == exp_after),
            "expected currency finding {exp_before} -> {exp_after}, got {findings:?}"
        );
    }
}

#[test]
fn detects_payment_term_changes() {
    let cases = [
        ("Invoices are due Net thirty (30) days from receipt.", "Invoices are due Net ninety (90) days from receipt."),
        ("Payment terms: Net 30.", "Payment terms: Net 60."),
        ("Paid within 15 business days.", "Paid within 45 business days."),
    ];

    for (before, after) in cases {
        let findings = analyze_changes(&[change(before, after)]);
        assert!(
            findings.iter().any(|f| f.kind == FindingKind::PaymentTerm),
            "expected payment_term finding for {before:?} -> {after:?}, got {findings:?}"
        );
    }
}

#[test]
fn detects_date_changes_across_formats() {
    let cases = [
        ("Effective March 15, 2026.", "Effective June 30, 2026.", "March 15, 2026", "June 30, 2026"),
        ("Signed on 2026-03-15.", "Signed on 2026-06-30.", "2026-03-15", "2026-06-30"),
        ("Expires 15 March 2026.", "Expires 30 June 2026.", "15 March 2026", "30 June 2026"),
    ];

    for (before, after, exp_before, exp_after) in cases {
        let findings = analyze_changes(&[change(before, after)]);
        assert!(
            findings.iter().any(|f| f.kind == FindingKind::Date
                && f.before == exp_before
                && f.after == exp_after),
            "expected date finding {exp_before} -> {exp_after}, got {findings:?}"
        );
    }
}

#[test]
fn detects_percentage_changes() {
    let findings = analyze_changes(&[change(
        "Annual escalation cap of 3.5%.",
        "Annual escalation cap of 7.5%.",
    )]);
    assert!(findings.iter().any(|f| f.kind == FindingKind::Percentage
        && f.before == "3.5%"
        && f.after == "7.5%"));
}

#[test]
fn detects_negation_and_obligation_flips() {
    let cases = [
        ("Client shall retain exclusive ownership.", "Client shall not retain exclusive ownership."),
        ("Party may terminate on notice.", "Party must terminate on notice."),
        ("Fees include travel expenses.", "Fees exclude travel expenses."),
        ("Agreement terminated with cause.", "Agreement terminated without cause."),
        ("Grants an exclusive license.", "Grants a non-exclusive license."),
        ("Memorandum is binding.", "Memorandum is non-binding."),
        ("Power is revocable.", "Power is irrevocable."),
    ];

    for (before, after) in cases {
        let findings = analyze_changes(&[change(before, after)]);
        assert!(
            findings.iter().any(|f| f.kind == FindingKind::NegationFlip),
            "expected negation_flip finding for {before:?} -> {after:?}, got {findings:?}"
        );
    }
}

#[test]
fn ignores_identical_clauses_and_plain_entity_renames() {
    assert!(analyze_changes(&[change(
        "Client shall retain $14,500.00 due Net 30 on March 15, 2026 (3.5%).",
        "Client shall retain $14,500.00 due Net 30 on March 15, 2026 (3.5%).",
    )])
    .is_empty());

    assert!(analyze_changes(&[change(
        "Entered into by Northwind Advisory LLC.",
        "Entered into by Meridian Logistics Corp.",
    )])
    .is_empty());
}

#[test]
fn deduplicates_and_assigns_sequential_ids() {
    let dup = change("Fee $14,500.00.", "Fee $12,500.00.");
    let other = change("Rate 3.5%.", "Rate 7.5%.");
    let findings = analyze_changes(&[dup.clone(), other, dup]);
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0].id, "f-001");
    assert_eq!(findings[1].id, "f-002");
}
