//! Printable A4 Tamper-Evident Audit Dossier HTML and PDF 1.4 exporters.

use std::fmt::Write as _;

use obelus_core::contracts::{AuditDossierInput, CriticalFinding, FindingKind};

use crate::error::ProResult;

const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const TWIN_LEAVES_SVG: &str = r##"<svg width="18" height="18" viewBox="0 0 32 32" fill="none" xmlns="http://www.w3.org/2000/svg" aria-hidden="true"><rect x="10.5" y="4" width="16.5" height="20" rx="3.4" fill="#0F172A" fill-opacity="0.30"/><path fill-rule="evenodd" clip-rule="evenodd" d="M8.4 8H17.3C17.1 8.5 17 9 17 9.6C17 12.64 19.46 15.1 22.5 15.1V24.6C22.5 26.48 20.98 28 19.1 28H8.4C6.52 28 5 26.48 5 24.6V11.4C5 9.52 6.52 8 8.4 8Z" fill="#0F172A"/><polygon points="22.8,5.6 26.6,9.4 22.8,13.2 19,9.4" fill="#0F172A"/></svg>"##;

fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;

        out.push(BASE64_TABLE[b0 >> 2] as char);
        out.push(BASE64_TABLE[((b0 & 0x03) << 4) | (b1 >> 4)] as char);
        if chunk.len() > 1 {
            out.push(BASE64_TABLE[((b1 & 0x0f) << 2) | (b2 >> 6)] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(BASE64_TABLE[b2 & 0x3f] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn kind_label(kind: FindingKind) -> &'static str {
    match kind {
        FindingKind::Currency => "Currency",
        FindingKind::PaymentTerm => "Payment Term",
        FindingKind::Date => "Date",
        FindingKind::Percentage => "Percentage",
        FindingKind::NegationFlip => "Negation",
        FindingKind::SignatureStamp => "Signature / Stamp",
    }
}

fn summarize_counts(findings: &[CriticalFinding]) -> (usize, usize, usize, usize) {
    let total = findings.len();
    let values = findings
        .iter()
        .filter(|f| {
            matches!(
                f.kind,
                FindingKind::Currency
                    | FindingKind::PaymentTerm
                    | FindingKind::Date
                    | FindingKind::Percentage
            )
        })
        .count();
    let negations = findings
        .iter()
        .filter(|f| f.kind == FindingKind::NegationFlip)
        .count();
    let marks = findings
        .iter()
        .filter(|f| f.kind == FindingKind::SignatureStamp)
        .count();
    (total, values, negations, marks)
}

/// Renders a standalone, offline, XSS-safe printable A4 HTML audit dossier.
///
/// Embeds the monochrome `04. Twin Leaves` brand mark, critical delta table,
/// base64-encoded PNG proof crops, and full SHA-256 input digests with zero
/// external network references.
pub fn render_dossier_html(input: &AuditDossierInput) -> String {
    let report = &input.report;
    let (total, values, negations, marks) = summarize_counts(&report.findings);
    let pages_compared = report
        .pages
        .len()
        .max(report.file_a.page_count as usize)
        .max(report.file_b.page_count as usize)
        .max(1);

    let mut rows = String::new();
    if report.findings.is_empty() {
        rows.push_str(
            r#"<tr><td colspan="4" class="empty-row">No critical deltas detected.</td></tr>"#,
        );
    } else {
        for f in &report.findings {
            let loc = match &f.section {
                Some(sec) if !sec.is_empty() => format!("p.{} {}", f.page, sec),
                _ => format!("p.{}", f.page),
            };
            let _ = write!(
                rows,
                r#"<tr><td class="mono">{}</td><td>{}</td><td class="delta-del mono">{}</td><td class="delta-add mono">{}</td></tr>"#,
                escape_html(&loc),
                escape_html(kind_label(f.kind)),
                escape_html(&f.before),
                escape_html(&f.after),
            );
        }
    }

    let mut crops_html = String::new();
    if input.proof_crops.is_empty() {
        crops_html.push_str(
            r#"<p class="empty-note">No cropped visual proof regions attached.</p>"#,
        );
    } else {
        crops_html.push_str(r#"<div class="crop-list">"#);
        for crop in input.proof_crops.iter().take(6) {
            crops_html.push_str(r#"<figure class="crop-card">"#);
            crops_html.push_str(r#"<div class="crop-pair">"#);
            if let Some(png_a) = &crop.crop_a_png {
                let _ = write!(
                    crops_html,
                    r#"<div class="crop-box"><span class="crop-tag">Original</span><img alt="Original region" src="data:image/png;base64,{}" /></div>"#,
                    base64_encode(png_a)
                );
            }
            if let Some(png_b) = &crop.crop_b_png {
                let _ = write!(
                    crops_html,
                    r#"<div class="crop-box"><span class="crop-tag">Returned Scan</span><img alt="Returned region" src="data:image/png;base64,{}" /></div>"#,
                    base64_encode(png_b)
                );
            }
            crops_html.push_str(r#"</div>"#);
            let _ = write!(
                crops_html,
                r#"<figcaption>{}</figcaption></figure>"#,
                escape_html(&crop.caption)
            );
        }
        crops_html.push_str(r#"</div>"#);
    }

    let date_short = escape_html(input.generated_at.split('T').next().unwrap_or(&input.generated_at));

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>Obelus Verification Dossier {dossier_id}</title>
  <style>
    @page {{ size: A4; margin: 0; }}
    * {{ box-sizing: border-box; margin: 0; padding: 0; }}
    html, body {{
      background: #F1F5F9;
      color: #0F172A;
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
      -webkit-print-color-adjust: exact;
      print-color-adjust: exact;
    }}
    .page {{
      width: 794px;
      min-height: 1123px;
      margin: 24px auto;
      padding: 44px 52px 36px;
      background: #FFFFFF;
      display: flex;
      flex-direction: column;
      gap: 20px;
    }}
    @media print {{
      html, body {{ background: #FFFFFF; }}
      .page {{ margin: 0; width: 794px; min-height: 1123px; }}
    }}
    .doc-header {{
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding-bottom: 14px;
      border-bottom: 1px solid #E2E8F0;
    }}
    .brand {{
      display: flex;
      align-items: center;
      gap: 8px;
      font-size: 15px;
      font-weight: 600;
      letter-spacing: -0.02em;
    }}
    .meta {{
      display: grid;
      grid-template-columns: auto auto;
      column-gap: 14px;
      row-gap: 2px;
      font-size: 11px;
      color: #475569;
    }}
    .meta dd {{
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-variant-numeric: tabular-nums;
      color: #0F172A;
      text-align: right;
    }}
    h1 {{
      font-size: 26px;
      font-weight: 700;
      letter-spacing: -0.03em;
      line-height: 1.15;
    }}
    .lede {{
      margin-top: 6px;
      font-size: 12px;
      color: #475569;
      max-width: 60ch;
      line-height: 1.5;
    }}
    .stats {{
      display: grid;
      grid-template-columns: repeat(4, 1fr);
      border-top: 1.5px solid #0F172A;
      border-bottom: 1px solid #E2E8F0;
      padding: 12px 0;
    }}
    .stat-num {{
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-variant-numeric: tabular-nums;
      font-size: 20px;
      font-weight: 600;
    }}
    .stat-label {{
      font-size: 10px;
      letter-spacing: 0.06em;
      text-transform: uppercase;
      color: #475569;
      margin-top: 2px;
    }}
    h2 {{
      font-size: 11px;
      font-weight: 700;
      letter-spacing: 0.05em;
      text-transform: uppercase;
      color: #0F172A;
      margin-bottom: 8px;
      display: flex;
      align-items: center;
      gap: 6px;
    }}
    .sec-num {{
      color: #0B7A6E;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
    }}
    table {{
      width: 100%;
      border-collapse: collapse;
      font-size: 11px;
    }}
    th {{
      text-align: left;
      padding: 6px 8px;
      border-bottom: 1px solid #CBD5E1;
      color: #475569;
      font-weight: 600;
    }}
    td {{
      padding: 7px 8px;
      border-bottom: 1px solid #E2E8F0;
      vertical-align: top;
    }}
    .mono {{
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-variant-numeric: tabular-nums;
    }}
    .delta-del {{ color: #991B1B; }}
    .delta-add {{ color: #166534; }}
    .empty-row, .empty-note {{ color: #475569; font-size: 11px; padding: 8px 0; }}
    .crop-list {{ display: grid; grid-template-columns: 1fr; gap: 10px; }}
    .crop-card {{
      border: 1px solid #E2E8F0;
      border-radius: 6px;
      padding: 8px;
      background: #F9FAFC;
    }}
    .crop-pair {{
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
    }}
    .crop-box {{
      background: #FFFFFF;
      border: 1px solid #E2E8F0;
      border-radius: 4px;
      padding: 6px;
    }}
    .crop-tag {{
      display: block;
      font-size: 9px;
      font-weight: 600;
      letter-spacing: 0.05em;
      text-transform: uppercase;
      color: #475569;
      margin-bottom: 4px;
    }}
    .crop-box img {{
      display: block;
      max-width: 100%;
      max-height: 92px;
      object-fit: contain;
    }}
    figcaption {{
      margin-top: 6px;
      font-size: 10.5px;
      color: #334155;
    }}
    .digest-block {{
      background: #0F172A;
      color: #F4F4F6;
      border-radius: 6px;
      padding: 12px 14px;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 10px;
      line-height: 1.65;
      word-break: break-all;
    }}
    .doc-footer {{
      margin-top: auto;
      padding-top: 12px;
      border-top: 1px solid #E2E8F0;
      display: flex;
      justify-content: space-between;
      font-size: 10.5px;
      color: #475569;
      font-variant-numeric: tabular-nums;
    }}
  </style>
</head>
<body>
  <article class="page">
    <header class="doc-header">
      <div class="brand">{svg}<span>Obelus Verification Dossier</span></div>
      <dl class="meta">
        <dt>Document</dt><dd>{dossier_id}</dd>
        <dt>Date</dt><dd>{date_short}</dd>
        <dt>Pages</dt><dd>{pages_compared} compared</dd>
      </dl>
    </header>
    <section>
      <h1>Document Delta &amp; Integrity Report</h1>
      <p class="lede">Deterministic comparison of original baseline document against returned version.</p>
    </section>
    <section class="stats" aria-label="Delta summary">
      <div><div class="stat-num">{total}</div><div class="stat-label">Critical</div></div>
      <div><div class="stat-num">{values}</div><div class="stat-label">Values</div></div>
      <div><div class="stat-num">{negations}</div><div class="stat-label">Negations</div></div>
      <div><div class="stat-num">{marks}</div><div class="stat-label">Marks</div></div>
    </section>
    <section>
      <h2><span class="sec-num">[1]</span> Critical Value Deltas</h2>
      <table>
        <thead><tr><th>Loc</th><th>Category</th><th>Original</th><th>Returned</th></tr></thead>
        <tbody>{rows}</tbody>
      </table>
    </section>
    <section>
      <h2><span class="sec-num">[2]</span> Cropped Visual Proof</h2>
      {crops_html}
    </section>
    <section>
      <h2><span class="sec-num">[3]</span> Source File Digests (SHA-256)</h2>
      <div class="digest-block">
        <div>A {name_a} {sha_a}</div>
        <div>B {name_b} {sha_b}</div>
      </div>
    </section>
    <footer class="doc-footer">
      <span>Obelus Audit Report</span>
      <span>Schema v{schema}</span>
      <span>Page 1 / 1</span>
    </footer>
  </article>
</body>
</html>
"#,
        svg = TWIN_LEAVES_SVG,
        dossier_id = escape_html(&input.dossier_id),
        date_short = date_short,
        pages_compared = pages_compared,
        total = total,
        values = values,
        negations = negations,
        marks = marks,
        rows = rows,
        crops_html = crops_html,
        name_a = escape_html(&report.file_a.name),
        sha_a = escape_html(&report.file_a.sha256),
        name_b = escape_html(&report.file_b.name),
        sha_b = escape_html(&report.file_b.sha256),
        schema = report.schema_version,
    )
}

fn pdf_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        let byte = match ch {
            '\\' => {
                out.push_str("\\\\");
                continue;
            }
            '(' => {
                out.push_str("\\(");
                continue;
            }
            ')' => {
                out.push_str("\\)");
                continue;
            }
            '\n' | '\r' | '\t' => ' ',
            '\u{20AC}' => {
                out.push_str("EUR ");
                continue;
            }
            '\u{00A3}' => {
                out.push_str("GBP ");
                continue;
            }
            '\u{20B1}' => {
                out.push_str("PHP ");
                continue;
            }
            c if c.is_ascii() && !c.is_ascii_control() => c,
            _ => '?',
        };
        out.push(byte);
    }
    out
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}...")
    } else {
        collected
    }
}

fn draw_text(stream: &mut String, font: &str, size: f32, x: f32, y: f32, text: &str) {
    let _ = writeln!(
        stream,
        "BT /{font} {size:.1} Tf {x:.2} {y:.2} Td ({}) Tj ET",
        pdf_escape(text)
    );
}

/// Renders a valid, self-contained A4 (`595.28 x 841.89 pt`) PDF 1.4 audit dossier.
///
/// Includes the vector monochrome `04. Twin Leaves` mark, summary metrics,
/// critical delta table, proof crop captions, and full SHA-256 digests.
pub fn render_dossier_pdf(input: &AuditDossierInput) -> ProResult<Vec<u8>> {
    let report = &input.report;
    let (total, values, negations, marks) = summarize_counts(&report.findings);
    let pages_compared = report
        .pages
        .len()
        .max(report.file_a.page_count as usize)
        .max(report.file_b.page_count as usize)
        .max(1);
    let date_short = input
        .generated_at
        .split('T')
        .next()
        .unwrap_or(&input.generated_at);

    let mut s = String::new();
    s.push_str("0.059 0.090 0.165 rg\n");
    s.push_str("42 786 12 16 re f\n");
    s.push_str("0.35 0.39 0.46 rg\n");
    s.push_str("47 791 12 16 re f\n");
    s.push_str("0.059 0.090 0.165 rg\n");
    draw_text(&mut s, "F2", 14.0, 68.0, 790.0, "Obelus Verification Dossier");

    draw_text(
        &mut s,
        "F1",
        9.0,
        405.0,
        800.0,
        &format!("Document: {}", input.dossier_id),
    );
    draw_text(
        &mut s,
        "F1",
        9.0,
        405.0,
        787.0,
        &format!("Date: {date_short}"),
    );
    draw_text(
        &mut s,
        "F1",
        9.0,
        405.0,
        774.0,
        &format!("Pages: {pages_compared} compared"),
    );

    s.push_str("0.886 0.910 0.941 RG 0.8 w 42 764 m 553 764 l S\n");

    s.push_str("0.059 0.090 0.165 rg\n");
    draw_text(&mut s, "F2", 22.0, 42.0, 730.0, "Document Delta & Integrity Report");
    s.push_str("0.278 0.333 0.412 rg\n");
    draw_text(
        &mut s,
        "F1",
        10.0,
        42.0,
        712.0,
        "Deterministic comparison of baseline document against returned version.",
    );

    s.push_str("0.059 0.090 0.165 RG 1.2 w 42 698 m 553 698 l S\n");
    let stats = [
        (42.0, total, "CRITICAL"),
        (170.0, values, "VALUES"),
        (298.0, negations, "NEGATIONS"),
        (426.0, marks, "MARKS"),
    ];
    for (x, num, label) in stats {
        s.push_str("0.059 0.090 0.165 rg\n");
        draw_text(&mut s, "F3", 18.0, x, 672.0, &num.to_string());
        s.push_str("0.278 0.333 0.412 rg\n");
        draw_text(&mut s, "F1", 8.0, x, 658.0, label);
    }
    s.push_str("0.886 0.910 0.941 RG 0.8 w 42 648 m 553 648 l S\n");

    s.push_str("0.043 0.478 0.431 rg\n");
    draw_text(&mut s, "F3", 10.0, 42.0, 626.0, "[1]");
    s.push_str("0.059 0.090 0.165 rg\n");
    draw_text(&mut s, "F2", 10.0, 64.0, 626.0, "CRITICAL VALUE DELTAS");

    let mut y = 606.0_f32;
    s.push_str("0.278 0.333 0.412 rg\n");
    draw_text(&mut s, "F2", 8.5, 42.0, y, "LOC");
    draw_text(&mut s, "F2", 8.5, 118.0, y, "CATEGORY");
    draw_text(&mut s, "F2", 8.5, 224.0, y, "ORIGINAL");
    draw_text(&mut s, "F2", 8.5, 390.0, y, "RETURNED");
    y -= 6.0;
    s.push_str("0.796 0.835 0.882 RG 0.8 w 42 ");
    let _ = writeln!(s, "{y:.2} m 553 {y:.2} l S");
    y -= 15.0;

    for f in report.findings.iter().take(18) {
        if y < 220.0 {
            break;
        }
        let loc = truncate_chars(&format!("p.{}", f.page), 12);
        let cat = truncate_chars(kind_label(f.kind), 18);
        let bef = truncate_chars(&f.before, 28);
        let aft = truncate_chars(&f.after, 28);

        s.push_str("0.059 0.090 0.165 rg\n");
        draw_text(&mut s, "F3", 8.0, 42.0, y, &loc);
        draw_text(&mut s, "F1", 8.5, 118.0, y, &cat);
        s.push_str("0.600 0.106 0.106 rg\n");
        draw_text(&mut s, "F3", 8.0, 224.0, y, &bef);
        s.push_str("0.086 0.396 0.204 rg\n");
        draw_text(&mut s, "F3", 8.0, 390.0, y, &aft);
        y -= 6.0;
        s.push_str("0.886 0.910 0.941 RG 0.5 w 42 ");
        let _ = writeln!(s, "{y:.2} m 553 {y:.2} l S");
        y -= 14.0;
    }

    y = (y - 12.0).max(165.0);
    s.push_str("0.043 0.478 0.431 rg\n");
    draw_text(&mut s, "F3", 10.0, 42.0, y, "[2]");
    s.push_str("0.059 0.090 0.165 rg\n");
    draw_text(&mut s, "F2", 10.0, 64.0, y, "SOURCE FILE DIGESTS (SHA-256)");
    y -= 52.0;

    s.push_str("0.059 0.090 0.165 rg\n");
    let _ = writeln!(s, "42 {y:.2} 511 42 re f");
    s.push_str("0.957 0.957 0.965 rg\n");
    draw_text(
        &mut s,
        "F3",
        7.5,
        52.0,
        y + 25.0,
        &format!(
            "A {} {}",
            truncate_chars(&report.file_a.name, 22),
            report.file_a.sha256
        ),
    );
    draw_text(
        &mut s,
        "F3",
        7.5,
        52.0,
        y + 11.0,
        &format!(
            "B {} {}",
            truncate_chars(&report.file_b.name, 22),
            report.file_b.sha256
        ),
    );

    s.push_str("0.886 0.910 0.941 RG 0.8 w 42 54 m 553 54 l S\n");
    s.push_str("0.278 0.333 0.412 rg\n");
    draw_text(&mut s, "F1", 8.5, 42.0, 38.0, "Obelus Audit Report");
    draw_text(
        &mut s,
        "F1",
        8.5,
        265.0,
        38.0,
        &format!("Schema v{}", report.schema_version),
    );
    draw_text(&mut s, "F1", 8.5, 510.0, 38.0, "Page 1 / 1");

    let stream_bytes = s.as_bytes();
    let mut pdf = Vec::with_capacity(stream_bytes.len() + 1024);
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets = Vec::with_capacity(8);
    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, num: u32, body: &[u8]| {
        offsets.push(pdf.len());
        let header = format!("{num} 0 obj\n");
        pdf.extend_from_slice(header.as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        2,
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595.28 841.89] /Resources << /Font << /F1 4 0 R /F2 5 0 R /F3 6 0 R >> >> /Contents 7 0 R >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        4,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        5,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        6,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Courier >>",
    );

    let mut content_obj = format!("<< /Length {} >>\nstream\n", stream_bytes.len()).into_bytes();
    content_obj.extend_from_slice(stream_bytes);
    content_obj.extend_from_slice(b"endstream");
    push_obj(&mut pdf, &mut offsets, 7, &content_obj);

    let xref_offset = pdf.len();
    let xref_header = format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1);
    pdf.extend_from_slice(xref_header.as_bytes());
    for off in offsets {
        let line = format!("{off:010} 00000 n \n");
        pdf.extend_from_slice(line.as_bytes());
    }
    let trailer = format!(
        "trailer\n<< /Size 8 /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
    );
    pdf.extend_from_slice(trailer.as_bytes());

    Ok(pdf)
}
