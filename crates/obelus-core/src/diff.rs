//! Deterministic word-box reading-order alignment and diff reporting.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::contracts::{DiffReport, FileDigest, PageDelta, Rect, WordBox, SCHEMA_VERSION};
use crate::radar::{self, TextChangeContext};

const MAX_MYERS_D: usize = 2048;
const CONTEXT_RADIUS: usize = 4;

/// JSON-serializable input payload for comparing two sets of extracted [`WordBox`] tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordBoxCompareRequest {
    pub file_a: FileDigest,
    pub file_b: FileDigest,
    pub boxes_a: Vec<WordBox>,
    pub boxes_b: Vec<WordBox>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditOp {
    Equal(usize, usize),
    Delete(usize),
    Insert(usize),
}

fn finite_or_zero(value: f32) -> f32 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn sort_reading_order<'a>(tokens: &mut Vec<&'a WordBox>) {
    if tokens.len() <= 1 {
        return;
    }

    tokens.sort_by(|a, b| {
        finite_or_zero(a.y)
            .total_cmp(&finite_or_zero(b.y))
            .then_with(|| finite_or_zero(a.x).total_cmp(&finite_or_zero(b.x)))
            .then_with(|| a.text.cmp(&b.text))
    });

    let mut heights: Vec<f32> = tokens
        .iter()
        .map(|t| finite_or_zero(t.h))
        .filter(|&h| h > 0.0)
        .collect();
    let median_h = if heights.is_empty() {
        12.0
    } else {
        heights.sort_by(f32::total_cmp);
        heights[heights.len() / 2]
    };
    let line_tol = (median_h * 0.5).max(2.0);

    let mut lines: Vec<(f32, Vec<&'a WordBox>)> = Vec::new();
    for tok in tokens.drain(..) {
        let y = finite_or_zero(tok.y);
        if let Some((line_y, line)) = lines.last_mut() {
            if (y - *line_y).abs() <= line_tol {
                line.push(tok);
                continue;
            }
        }
        lines.push((y, vec![tok]));
    }

    for (_, mut line) in lines {
        line.sort_by(|a, b| {
            finite_or_zero(a.x)
                .total_cmp(&finite_or_zero(b.x))
                .then_with(|| a.text.cmp(&b.text))
        });
        tokens.extend(line);
    }
}

fn myers_diff(a: &[&str], b: &[&str]) -> Vec<EditOp> {
    let n = a.len();
    let m = b.len();
    if n == 0 && m == 0 {
        return Vec::new();
    }
    if n == 0 {
        return (0..m).map(EditOp::Insert).collect();
    }
    if m == 0 {
        return (0..n).map(EditOp::Delete).collect();
    }

    let max_d = (n + m).min(MAX_MYERS_D);
    let offset = max_d as isize;
    let width = max_d * 2 + 1;
    let mut v = vec![0isize; width];
    let mut trace: Vec<Vec<isize>> = Vec::new();

    let mut found_d = None;
    for d in 0..=max_d {
        trace.push(v.clone());
        let d_i = d as isize;
        let mut k = -d_i;
        while k <= d_i {
            let idx = (k + offset) as usize;
            let mut x = if k == -d_i || (k != d_i && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = x - k;
            while (x as usize) < n && (y as usize) < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if x as usize >= n && y as usize >= m {
                found_d = Some(d);
                break;
            }
            k += 2;
        }
        if found_d.is_some() {
            break;
        }
    }

    let Some(final_d) = found_d else {
        return fallback_diff(a, b);
    };

    let mut ops = Vec::with_capacity(n + m);
    let mut x = n as isize;
    let mut y = m as isize;

    for d in (0..=final_d).rev() {
        let d_i = d as isize;
        let prev_v = &trace[d];
        let k = x - y;
        let prev_k = if d == 0 {
            k
        } else if k == -d_i
            || (k != d_i && prev_v[(k - 1 + offset) as usize] < prev_v[(k + 1 + offset) as usize])
        {
            k + 1
        } else {
            k - 1
        };

        let prev_x = if d == 0 {
            0
        } else {
            prev_v[(prev_k + offset) as usize]
        };
        let prev_y = prev_x - prev_k;

        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            ops.push(EditOp::Equal(x as usize, y as usize));
        }

        if d > 0 {
            if x == prev_x {
                y -= 1;
                ops.push(EditOp::Insert(y as usize));
            } else {
                x -= 1;
                ops.push(EditOp::Delete(x as usize));
            }
        }
    }

    ops.reverse();
    ops
}

/// Linear fallback used when a single page exceeds [`MAX_MYERS_D`] edits.
fn fallback_diff(a: &[&str], b: &[&str]) -> Vec<EditOp> {
    let mut prefix = 0;
    while prefix < a.len() && prefix < b.len() && a[prefix] == b[prefix] {
        prefix += 1;
    }

    let mut suffix = 0;
    while suffix < a.len() - prefix
        && suffix < b.len() - prefix
        && a[a.len() - 1 - suffix] == b[b.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let mut ops = Vec::with_capacity(a.len() + b.len());
    for i in 0..prefix {
        ops.push(EditOp::Equal(i, i));
    }
    for i in prefix..(a.len() - suffix) {
        ops.push(EditOp::Delete(i));
    }
    for j in prefix..(b.len() - suffix) {
        ops.push(EditOp::Insert(j));
    }
    for k in 0..suffix {
        ops.push(EditOp::Equal(a.len() - suffix + k, b.len() - suffix + k));
    }
    ops
}

fn union_rect(boxes: &[&WordBox]) -> Option<Rect> {
    let first = boxes.first()?;
    let mut min_x = finite_or_zero(first.x);
    let mut min_y = finite_or_zero(first.y);
    let mut max_x = min_x + finite_or_zero(first.w).max(0.0);
    let mut max_y = min_y + finite_or_zero(first.h).max(0.0);

    for b in &boxes[1..] {
        let x0 = finite_or_zero(b.x);
        let y0 = finite_or_zero(b.y);
        let x1 = x0 + finite_or_zero(b.w).max(0.0);
        let y1 = y0 + finite_or_zero(b.h).max(0.0);
        min_x = min_x.min(x0);
        min_y = min_y.min(y0);
        max_x = max_x.max(x1);
        max_y = max_y.max(y1);
    }

    Some(Rect {
        x: min_x,
        y: min_y,
        w: (max_x - min_x).max(0.0),
        h: (max_y - min_y).max(0.0),
    })
}

fn anchor_rect(tokens: &[&WordBox], ops: &[EditOp], pos: usize, is_a: bool) -> Option<Rect> {
    for idx in (0..pos).rev() {
        if let EditOp::Equal(ai, bi) = ops[idx] {
            return Some(tokens[if is_a { ai } else { bi }].rect());
        }
    }
    for op in &ops[pos..] {
        if let EditOp::Equal(ai, bi) = *op {
            return Some(tokens[if is_a { ai } else { bi }].rect());
        }
    }
    None
}

/// Compares two ordered or unordered sets of [`WordBox`] tokens across pages.
///
/// Emits a [`DiffReport`] containing per-page changed bounding boxes and
/// deduplicated Critical Value Radar findings.
pub fn compare_word_boxes(
    file_a: FileDigest,
    file_b: FileDigest,
    boxes_a: &[WordBox],
    boxes_b: &[WordBox],
) -> DiffReport {
    let mut pages_a: BTreeMap<u32, Vec<&WordBox>> = BTreeMap::new();
    let mut pages_b: BTreeMap<u32, Vec<&WordBox>> = BTreeMap::new();

    for b in boxes_a {
        pages_a.entry(b.page).or_default().push(b);
    }
    for b in boxes_b {
        pages_b.entry(b.page).or_default().push(b);
    }

    let mut page_numbers: BTreeMap<u32, ()> = BTreeMap::new();
    for &p in pages_a.keys().chain(pages_b.keys()) {
        page_numbers.insert(p, ());
    }

    let mut pages = Vec::with_capacity(page_numbers.len());
    let mut change_contexts = Vec::new();

    for page in page_numbers.into_keys() {
        let mut tokens_a = pages_a.remove(&page).unwrap_or_default();
        let mut tokens_b = pages_b.remove(&page).unwrap_or_default();
        sort_reading_order(&mut tokens_a);
        sort_reading_order(&mut tokens_b);

        let texts_a: Vec<&str> = tokens_a.iter().map(|t| t.text.as_str()).collect();
        let texts_b: Vec<&str> = tokens_b.iter().map(|t| t.text.as_str()).collect();
        let ops = myers_diff(&texts_a, &texts_b);

        let mut removed_boxes = Vec::new();
        let mut added_boxes = Vec::new();
        let mut change_count: u32 = 0;

        let mut i = 0;
        while i < ops.len() {
            if matches!(ops[i], EditOp::Equal(_, _)) {
                i += 1;
                continue;
            }

            let start = i;
            let mut del_boxes = Vec::new();
            let mut add_boxes = Vec::new();
            while i < ops.len() && !matches!(ops[i], EditOp::Equal(_, _)) {
                match ops[i] {
                    EditOp::Delete(ai) => {
                        let wb = tokens_a[ai];
                        removed_boxes.push(wb.rect());
                        del_boxes.push(wb);
                    }
                    EditOp::Insert(bi) => {
                        let wb = tokens_b[bi];
                        added_boxes.push(wb.rect());
                        add_boxes.push(wb);
                    }
                    EditOp::Equal(_, _) => {}
                }
                i += 1;
            }

            change_count = change_count.saturating_add(1);

            let mut ctx_before = Vec::new();
            let mut ctx_after = Vec::new();

            let lead_start = start.saturating_sub(CONTEXT_RADIUS);
            for op in &ops[lead_start..start] {
                if let EditOp::Equal(ai, bi) = *op {
                    ctx_before.push(tokens_a[ai].text.as_str());
                    ctx_after.push(tokens_b[bi].text.as_str());
                }
            }
            for wb in &del_boxes {
                ctx_before.push(wb.text.as_str());
            }
            for wb in &add_boxes {
                ctx_after.push(wb.text.as_str());
            }
            let trail_end = (i + CONTEXT_RADIUS).min(ops.len());
            for op in &ops[i..trail_end] {
                if let EditOp::Equal(ai, bi) = *op {
                    ctx_before.push(tokens_a[ai].text.as_str());
                    ctx_after.push(tokens_b[bi].text.as_str());
                }
            }

            let box_a =
                union_rect(&del_boxes).or_else(|| anchor_rect(&tokens_a, &ops, start, true));
            let box_b =
                union_rect(&add_boxes).or_else(|| anchor_rect(&tokens_b, &ops, start, false));

            change_contexts.push(TextChangeContext {
                page,
                section: None,
                before: ctx_before.join(" "),
                after: ctx_after.join(" "),
                box_a,
                box_b,
            });
        }

        pages.push(PageDelta {
            page,
            deskew_deg: 0.0,
            change_count,
            removed_boxes,
            added_boxes,
            heatmap_png: None,
        });
    }

    let findings = radar::analyze_changes(&change_contexts);

    DiffReport {
        schema_version: SCHEMA_VERSION,
        file_a,
        file_b,
        pages,
        findings,
        docx: None,
    }
}
