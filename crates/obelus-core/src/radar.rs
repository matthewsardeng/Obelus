//! Critical Value Radar extracting high-impact legal and financial changes.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use crate::contracts::{CriticalFinding, FindingKind, Rect};

/// Paired text change with optional page coordinates for Radar analysis.
#[derive(Debug, Clone)]
pub struct TextChangeContext {
    pub page: u32,
    pub section: Option<String>,
    pub before: String,
    pub after: String,
    pub box_a: Option<Rect>,
    pub box_b: Option<Rect>,
}

static CURRENCY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)(?:[\$\x{20AC}\x{00A3}\x{20B1}]|\b(?:USD|EUR|GBP|PHP|JPY|CAD|AUD)\s+)\s*\d{1,3}(?:,\d{3})*(?:\.\d{1,2})?|\b(?:USD|EUR|GBP|PHP|JPY|CAD|AUD)\s+\d+(?:\.\d{1,2})?|[\$\x{20AC}\x{00A3}\x{20B1}]\d+(?:\.\d{1,2})?",
    )
    .expect("valid currency regex")
});

static PAYMENT_TERM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:net\s+\d+\s*(?:days?)?|net\s+[a-z]+\s*\(\d+\)\s*(?:calendar|business)?\s*days?|[a-z]+\s*\(\d+\)\s*(?:calendar|business)?\s*days?|within\s+\d+\s+(?:calendar|business)?\s*days?|\d+\s+(?:calendar|business)\s+days?)\b",
    )
    .expect("valid payment term regex")
});

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| {
    let month = r"(?:Jan(?:uary)?|Feb(?:ruary)?|Mar(?:ch)?|Apr(?:il)?|May|Jun(?:e)?|Jul(?:y)?|Aug(?:ust)?|Sep(?:t(?:ember)?)?|Oct(?:ober)?|Nov(?:ember)?|Dec(?:ember)?)";
    Regex::new(&format!(
        r"(?i)\b(?:{month}\s+\d{{1,2}}(?:,\s*|\s+)\d{{4}}|\d{{1,2}}\s+{month}\s+\d{{4}}|\d{{4}}-\d{{2}}-\d{{2}})\b"
    ))
    .expect("valid date regex")
});

static PERCENTAGE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b\d+(?:\.\d+)?%").expect("valid percentage regex"));

static MODAL_NEG_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(shall|will|must|may|can|should|is|are|does|do)\s+(not\s+)?([a-z]+)\b")
        .expect("valid modal negation regex")
});

const ANTONYM_PAIRS: &[(&str, &str)] = &[
    ("may", "must"),
    ("include", "exclude"),
    ("includes", "excludes"),
    ("included", "excluded"),
    ("including", "excluding"),
    ("with", "without"),
    ("exclusive", "non-exclusive"),
    ("binding", "non-binding"),
    ("revocable", "irrevocable"),
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct FindingKey {
    page: u32,
    section: Option<String>,
    kind_order: u8,
    before: String,
    after: String,
}

fn kind_sort_order(kind: FindingKind) -> u8 {
    match kind {
        FindingKind::Currency => 0,
        FindingKind::PaymentTerm => 1,
        FindingKind::Date => 2,
        FindingKind::Percentage => 3,
        FindingKind::NegationFlip => 4,
        FindingKind::SignatureStamp => 5,
    }
}

fn normalize_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_matches(re: &Regex, text: &str) -> Vec<String> {
    re.find_iter(text)
        .map(|m| normalize_ws(m.as_str()))
        .collect()
}

fn pair_changed_values(before_vals: Vec<String>, after_vals: Vec<String>) -> Vec<(String, String)> {
    if before_vals == after_vals {
        return Vec::new();
    }

    let max_len = before_vals.len().max(after_vals.len());
    let mut pairs = Vec::new();

    for i in 0..max_len {
        let b = before_vals.get(i).cloned().unwrap_or_default();
        let a = after_vals.get(i).cloned().unwrap_or_default();
        if !b.eq_ignore_ascii_case(&a) {
            pairs.push((b, a));
        }
    }

    pairs
}

fn push_finding(
    out: &mut Vec<CriticalFinding>,
    seen: &mut BTreeSet<FindingKey>,
    ctx: &TextChangeContext,
    kind: FindingKind,
    before: String,
    after: String,
    note: &str,
) {
    let key = FindingKey {
        page: ctx.page,
        section: ctx.section.clone(),
        kind_order: kind_sort_order(kind),
        before: before.clone(),
        after: after.clone(),
    };
    if !seen.insert(key) {
        return;
    }

    out.push(CriticalFinding {
        id: String::new(),
        kind,
        page: ctx.page,
        section: ctx.section.clone(),
        before,
        after,
        note: note.to_string(),
        box_a: ctx.box_a,
        box_b: ctx.box_b,
    });
}

fn detect_modal_negations(before: &str, after: &str) -> Vec<(String, String)> {
    let before_caps: Vec<(String, String, bool, String)> = MODAL_NEG_RE
        .captures_iter(before)
        .map(|c| {
            let full = normalize_ws(&c[0]);
            let modal = c[1].to_ascii_lowercase();
            let negated = c.get(2).is_some();
            let verb = c[3].to_ascii_lowercase();
            (full, modal, negated, verb)
        })
        .collect();

    let after_caps: Vec<(String, String, bool, String)> = MODAL_NEG_RE
        .captures_iter(after)
        .map(|c| {
            let full = normalize_ws(&c[0]);
            let modal = c[1].to_ascii_lowercase();
            let negated = c.get(2).is_some();
            let verb = c[3].to_ascii_lowercase();
            (full, modal, negated, verb)
        })
        .collect();

    let mut flips = Vec::new();
    for (b_full, b_modal, b_neg, b_verb) in &before_caps {
        for (a_full, a_modal, a_neg, a_verb) in &after_caps {
            if b_modal == a_modal && b_verb == a_verb && b_neg != a_neg {
                flips.push((b_full.clone(), a_full.clone()));
            }
        }
    }
    flips
}

fn tokenize_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|tok| !tok.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn detect_antonym_flips(before: &str, after: &str) -> Vec<(String, String)> {
    let tokens_b = tokenize_words(before);
    let tokens_a = tokenize_words(after);

    let mut flips = Vec::new();
    for &(left, right) in ANTONYM_PAIRS {
        let b_left = tokens_b.iter().any(|t| t == left);
        let b_right = tokens_b.iter().any(|t| t == right);
        let a_left = tokens_a.iter().any(|t| t == left);
        let a_right = tokens_a.iter().any(|t| t == right);

        if b_left && !b_right && !a_left && a_right {
            flips.push((left.to_string(), right.to_string()));
        } else if b_right && !b_left && !a_right && a_left {
            flips.push((right.to_string(), left.to_string()));
        }
    }
    flips
}

/// Analyzes paired text changes and emits deduplicated, deterministically ordered findings.
pub fn analyze_changes(changes: &[TextChangeContext]) -> Vec<CriticalFinding> {
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();

    for ctx in changes {
        let before = normalize_ws(&ctx.before);
        let after = normalize_ws(&ctx.after);
        if before == after {
            continue;
        }

        for (b, a) in pair_changed_values(
            extract_matches(&CURRENCY_RE, &before),
            extract_matches(&CURRENCY_RE, &after),
        ) {
            push_finding(
                &mut findings,
                &mut seen,
                ctx,
                FindingKind::Currency,
                b,
                a,
                "Currency amount changed",
            );
        }

        for (b, a) in pair_changed_values(
            extract_matches(&PAYMENT_TERM_RE, &before),
            extract_matches(&PAYMENT_TERM_RE, &after),
        ) {
            push_finding(
                &mut findings,
                &mut seen,
                ctx,
                FindingKind::PaymentTerm,
                b,
                a,
                "Payment term duration changed",
            );
        }

        for (b, a) in pair_changed_values(
            extract_matches(&DATE_RE, &before),
            extract_matches(&DATE_RE, &after),
        ) {
            push_finding(
                &mut findings,
                &mut seen,
                ctx,
                FindingKind::Date,
                b,
                a,
                "Date value changed",
            );
        }

        for (b, a) in pair_changed_values(
            extract_matches(&PERCENTAGE_RE, &before),
            extract_matches(&PERCENTAGE_RE, &after),
        ) {
            push_finding(
                &mut findings,
                &mut seen,
                ctx,
                FindingKind::Percentage,
                b,
                a,
                "Percentage value changed",
            );
        }

        let mut polarity_flips = detect_modal_negations(&before, &after);
        polarity_flips.extend(detect_antonym_flips(&before, &after));
        for (b, a) in polarity_flips {
            push_finding(
                &mut findings,
                &mut seen,
                ctx,
                FindingKind::NegationFlip,
                b,
                a,
                "Obligation or polarity changed",
            );
        }
    }

    findings.sort_by(|a, b| {
        (
            a.page,
            &a.section,
            kind_sort_order(a.kind),
            &a.before,
            &a.after,
        )
            .cmp(&(
                b.page,
                &b.section,
                kind_sort_order(b.kind),
                &b.before,
                &b.after,
            ))
    });

    for (idx, finding) in findings.iter_mut().enumerate() {
        finding.id = format!("f-{:03}", idx + 1);
    }

    findings
}
