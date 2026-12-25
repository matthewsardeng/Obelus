//! Handwritten signature and wet-ink stamp presence detector.

use std::collections::VecDeque;

use obelus_core::contracts::{CriticalFinding, FindingKind, Rect};

use crate::image::RgbaImage;

const TILE_SIZE: usize = 8;
const INK_LUMA_MAX: u32 = 215;
const DELTA_MIN: i32 = 25;
const CHROMA_MIN: u8 = 30;
const MONO_REGISTRATION_TOLERANCE: usize = 5;

#[inline]
fn luminance(r: u8, g: u8, b: u8) -> u32 {
    (299u32 * r as u32 + 587u32 * g as u32 + 114u32 * b as u32) / 1000
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MarkClass {
    WetInkStamp,
    HandwrittenSignature,
}

#[derive(Debug, Clone)]
struct DetectedMark {
    class: MarkClass,
    rect: Rect,
    chromatic_ratio: f32,
    red_ratio: f32,
    blue_ratio: f32,
}

fn classify_component(
    src: &RgbaImage,
    mask: &[bool],
    width: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> Option<DetectedMark> {
    let mut bx0 = width;
    let mut by0 = y1;
    let mut bx1 = 0usize;
    let mut by1 = 0usize;
    let mut pixel_count: u32 = 0;
    let mut chromatic: u32 = 0;
    let mut red_px: u32 = 0;
    let mut blue_px: u32 = 0;

    for y in y0..y1 {
        let row = y * width;
        for x in x0..x1 {
            if !mask[row + x] {
                continue;
            }
            bx0 = bx0.min(x);
            by0 = by0.min(y);
            bx1 = bx1.max(x + 1);
            by1 = by1.max(y + 1);
            pixel_count += 1;

            let idx = (y * src.width as usize + x) * 4;
            let r = src.rgba[idx];
            let g = src.rgba[idx + 1];
            let b = src.rgba[idx + 2];
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            if max_c.saturating_sub(min_c) >= CHROMA_MIN {
                chromatic += 1;
                if r > g.saturating_add(20) && r > b.saturating_add(20) {
                    red_px += 1;
                } else if b > r.saturating_add(15) && b >= g {
                    blue_px += 1;
                }
            }
        }
    }

    if bx1 <= bx0 || by1 <= by0 || pixel_count == 0 {
        return None;
    }

    let w = (bx1 - bx0) as f32;
    let h = (by1 - by0) as f32;
    let aspect = w / h.max(1.0);
    let area = (w * h).max(1.0);
    let fill_ratio = pixel_count as f32 / area;
    let chromatic_ratio = chromatic as f32 / pixel_count as f32;
    let red_ratio = red_px as f32 / pixel_count as f32;
    let blue_ratio = blue_px as f32 / pixel_count as f32;

    if h <= 12.0 || (aspect > 9.0 && h <= 18.0) {
        return None;
    }
    if w <= 44.0 && h <= 44.0 && chromatic_ratio < 0.25 {
        return None;
    }
    if h <= 36.0 && chromatic_ratio < 0.20 {
        return None;
    }

    let rect = Rect {
        x: bx0 as f32,
        y: by0 as f32,
        w,
        h,
    };

    let is_stamp = w >= 65.0
        && h >= 65.0
        && pixel_count >= 400
        && ((0.55..=1.85).contains(&aspect) && (chromatic_ratio >= 0.30 || w.min(h) >= 85.0)
            || (red_ratio >= 0.30 && w.min(h) >= 80.0));
    if is_stamp {
        return Some(DetectedMark {
            class: MarkClass::WetInkStamp,
            rect,
            chromatic_ratio,
            red_ratio,
            blue_ratio,
        });
    }

    let is_colored_signature =
        chromatic_ratio >= 0.30 && w >= 70.0 && h >= 22.0 && pixel_count >= 120;
    let is_monochrome_signature = h >= 40.0
        && w >= 100.0
        && (1.5..=8.5).contains(&aspect)
        && (0.03..=0.40).contains(&fill_ratio)
        && pixel_count >= 250;

    if is_colored_signature || is_monochrome_signature {
        return Some(DetectedMark {
            class: MarkClass::HandwrittenSignature,
            rect,
            chromatic_ratio,
            red_ratio,
            blue_ratio,
        });
    }

    None
}

fn scan_mask(src: &RgbaImage, mask: &[bool], width: usize, height: usize) -> Vec<DetectedMark> {
    let tiles_x = width.div_ceil(TILE_SIZE);
    let tiles_y = height.div_ceil(TILE_SIZE);
    let mut tile_active = vec![false; tiles_x * tiles_y];

    for y in 0..height {
        let ty = y / TILE_SIZE;
        let row = y * width;
        for x in 0..width {
            if mask[row + x] {
                tile_active[ty * tiles_x + (x / TILE_SIZE)] = true;
            }
        }
    }

    let mut visited = vec![false; tiles_x * tiles_y];
    let mut queue = VecDeque::new();
    let mut marks = Vec::new();

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let start = ty * tiles_x + tx;
            if visited[start] || !tile_active[start] {
                continue;
            }
            visited[start] = true;
            queue.push_back((tx, ty));

            let mut min_tx = tx;
            let mut max_tx = tx;
            let mut min_ty = ty;
            let mut max_ty = ty;

            while let Some((cx, cy)) = queue.pop_front() {
                min_tx = min_tx.min(cx);
                max_tx = max_tx.max(cx);
                min_ty = min_ty.min(cy);
                max_ty = max_ty.max(cy);

                let y_lo = cy.saturating_sub(1);
                let y_hi = (cy + 1).min(tiles_y - 1);
                let x_lo = cx.saturating_sub(1);
                let x_hi = (cx + 1).min(tiles_x - 1);

                for ny in y_lo..=y_hi {
                    for nx in x_lo..=x_hi {
                        let nidx = ny * tiles_x + nx;
                        if !visited[nidx] && tile_active[nidx] {
                            visited[nidx] = true;
                            queue.push_back((nx, ny));
                        }
                    }
                }
            }

            let x0 = min_tx * TILE_SIZE;
            let y0 = min_ty * TILE_SIZE;
            let x1 = ((max_tx + 1) * TILE_SIZE).min(width);
            let y1 = ((max_ty + 1) * TILE_SIZE).min(height);

            if let Some(mark) = classify_component(src, mask, width, x0, y0, x1, y1) {
                marks.push(mark);
            }
        }
    }

    marks
}

fn describe_mark(mark: &DetectedMark) -> (&'static str, String) {
    let color_note = if mark.red_ratio >= 0.25 {
        "crimson/red ink"
    } else if mark.blue_ratio >= 0.25 {
        "blue ink"
    } else if mark.chromatic_ratio >= 0.30 {
        "colored ink"
    } else {
        "monochrome ink"
    };

    match mark.class {
        MarkClass::WetInkStamp => (
            "Wet-ink stamp",
            format!("Detected {color_note} stamp region"),
        ),
        MarkClass::HandwrittenSignature => (
            "Handwritten signature",
            format!("Detected {color_note} signature stroke"),
        ),
    }
}

fn has_ink_near(ink: &[bool], width: usize, height: usize, x: usize, y: usize, radius: usize) -> bool {
    let x0 = x.saturating_sub(radius);
    let x1 = (x + radius).min(width - 1);
    let y0 = y.saturating_sub(radius);
    let y1 = (y + radius).min(height - 1);
    for ny in y0..=y1 {
        let row = ny * width;
        for nx in x0..=x1 {
            if ink[row + nx] {
                return true;
            }
        }
    }
    false
}

fn is_chromatic(r: u8, g: u8, b: u8) -> bool {
    r.max(g).max(b).saturating_sub(r.min(g).min(b)) >= CHROMA_MIN
}

/// Detects added or removed handwritten signatures and wet-ink stamps between aligned pages.
///
/// Uses a small registration neighborhood for achromatic pixels so sub-pixel
/// residual deskew fringes do not trigger false positives, and explicitly rejects
/// thin horizontal signature rules, small form checkboxes, and body-text lines.
pub fn detect_signatures_and_stamps(
    page: u32,
    reference: &RgbaImage,
    candidate: &RgbaImage,
) -> Vec<CriticalFinding> {
    let width = reference.width.min(candidate.width) as usize;
    let height = reference.height.min(candidate.height) as usize;
    if width < TILE_SIZE || height < TILE_SIZE {
        return Vec::new();
    }

    let pixels = width * height;
    let mut ref_ink = vec![false; pixels];
    let mut cand_ink = vec![false; pixels];
    let mut added_mask = vec![false; pixels];
    let mut removed_mask = vec![false; pixels];

    for y in 0..height {
        let ref_row = y * reference.width as usize;
        let cand_row = y * candidate.width as usize;
        let mask_row = y * width;
        for x in 0..width {
            let ri = (ref_row + x) * 4;
            let ci = (cand_row + x) * 4;
            let ref_lum = luminance(
                reference.rgba[ri],
                reference.rgba[ri + 1],
                reference.rgba[ri + 2],
            );
            let cand_lum = luminance(
                candidate.rgba[ci],
                candidate.rgba[ci + 1],
                candidate.rgba[ci + 2],
            );
            ref_ink[mask_row + x] = ref_lum < INK_LUMA_MAX;
            cand_ink[mask_row + x] = cand_lum < INK_LUMA_MAX;
        }
    }

    for y in 0..height {
        let ref_row = y * reference.width as usize;
        let cand_row = y * candidate.width as usize;
        let mask_row = y * width;
        for x in 0..width {
            let ri = (ref_row + x) * 4;
            let ci = (cand_row + x) * 4;
            let ref_lum = luminance(
                reference.rgba[ri],
                reference.rgba[ri + 1],
                reference.rgba[ri + 2],
            );
            let cand_lum = luminance(
                candidate.rgba[ci],
                candidate.rgba[ci + 1],
                candidate.rgba[ci + 2],
            );
            let delta = ref_lum as i32 - cand_lum as i32;
            let idx = mask_row + x;
            if cand_ink[idx] && delta > DELTA_MIN {
                let colored = is_chromatic(
                    candidate.rgba[ci],
                    candidate.rgba[ci + 1],
                    candidate.rgba[ci + 2],
                );
                if colored || !has_ink_near(&ref_ink, width, height, x, y, MONO_REGISTRATION_TOLERANCE) {
                    added_mask[idx] = true;
                }
            } else if ref_ink[idx] && -delta > DELTA_MIN {
                let colored = is_chromatic(
                    reference.rgba[ri],
                    reference.rgba[ri + 1],
                    reference.rgba[ri + 2],
                );
                if colored || !has_ink_near(&cand_ink, width, height, x, y, MONO_REGISTRATION_TOLERANCE) {
                    removed_mask[idx] = true;
                }
            }
        }
    }

    let mut entries: Vec<(bool, DetectedMark)> = Vec::new();
    for mark in scan_mask(candidate, &added_mask, width, height) {
        entries.push((true, mark));
    }
    for mark in scan_mask(reference, &removed_mask, width, height) {
        entries.push((false, mark));
    }

    entries.sort_by(|a, b| {
        a.1.rect
            .y
            .total_cmp(&b.1.rect.y)
            .then_with(|| a.1.rect.x.total_cmp(&b.1.rect.x))
    });

    entries
        .into_iter()
        .enumerate()
        .map(|(idx, (added, mark))| {
            let (label, detail) = describe_mark(&mark);
            let (before, after, box_a, box_b) = if added {
                ("Blank".to_string(), label.to_string(), None, Some(mark.rect))
            } else {
                (label.to_string(), "Blank".to_string(), Some(mark.rect), None)
            };
            CriticalFinding {
                id: format!("sig-{:03}", idx + 1),
                kind: FindingKind::SignatureStamp,
                page,
                section: Some("Execution & Marks".to_string()),
                before,
                after,
                note: detail,
                box_a,
                box_b,
            }
        })
        .collect()
}
