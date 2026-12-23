//! Illumination normalization, skew estimation, rotation, and translation alignment.

use crate::image::RgbaImage;

const BG_BLOCK_SIZE: usize = 16;
const BG_BLUR_RADIUS: usize = 3;
const INK_LUMA_THRESHOLD: u32 = 185;
const MIN_DESKEW_DEG: f32 = 0.15;

/// Output of [`deskew_and_normalize`].
#[derive(Debug, Clone)]
pub struct DeskewResult {
    pub image: RgbaImage,
    /// Detected clockwise skew angle in degrees of the input scan.
    pub deskew_deg: f32,
}

#[inline]
fn luminance(r: u8, g: u8, b: u8) -> u32 {
    (299u32 * r as u32 + 587u32 * g as u32 + 114u32 * b as u32) / 1000
}

fn box_blur_grid(grid: &[[f32; 3]], gw: usize, gh: usize, radius: usize) -> Vec<[f32; 3]> {
    let mut horiz = vec![[0.0f32; 3]; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius).min(gw - 1);
            let mut sum = [0.0f32; 3];
            let count = (x1 - x0 + 1) as f32;
            for nx in x0..=x1 {
                let p = grid[y * gw + nx];
                sum[0] += p[0];
                sum[1] += p[1];
                sum[2] += p[2];
            }
            horiz[y * gw + x] = [sum[0] / count, sum[1] / count, sum[2] / count];
        }
    }

    let mut vert = vec![[0.0f32; 3]; gw * gh];
    for y in 0..gh {
        let y0 = y.saturating_sub(radius);
        let y1 = (y + radius).min(gh - 1);
        let count = (y1 - y0 + 1) as f32;
        for x in 0..gw {
            let mut sum = [0.0f32; 3];
            for ny in y0..=y1 {
                let p = horiz[ny * gw + x];
                sum[0] += p[0];
                sum[1] += p[1];
                sum[2] += p[2];
            }
            vert[y * gw + x] = [sum[0] / count, sum[1] / count, sum[2] / count];
        }
    }
    vert
}

/// Estimates and divides out uneven paper tint and radial shadow vignettes.
///
/// Uses the 88th percentile per block to ignore ink strokes while normalizing
/// paper background to neutral white and preserving chromatic ink ratios.
pub fn normalize_illumination(img: &RgbaImage) -> RgbaImage {
    let w = img.width as usize;
    let h = img.height as usize;
    if w == 0 || h == 0 {
        return img.clone();
    }

    let gw = w.div_ceil(BG_BLOCK_SIZE);
    let gh = h.div_ceil(BG_BLOCK_SIZE);
    let mut grid = vec![[255.0f32; 3]; gw * gh];
    let mut rs = Vec::with_capacity(BG_BLOCK_SIZE * BG_BLOCK_SIZE);
    let mut gs = Vec::with_capacity(BG_BLOCK_SIZE * BG_BLOCK_SIZE);
    let mut bs = Vec::with_capacity(BG_BLOCK_SIZE * BG_BLOCK_SIZE);

    for gy in 0..gh {
        let y0 = gy * BG_BLOCK_SIZE;
        let y1 = (y0 + BG_BLOCK_SIZE).min(h);
        for gx in 0..gw {
            let x0 = gx * BG_BLOCK_SIZE;
            let x1 = (x0 + BG_BLOCK_SIZE).min(w);
            rs.clear();
            gs.clear();
            bs.clear();
            for y in y0..y1 {
                let row = y * w;
                for x in x0..x1 {
                    let idx = (row + x) * 4;
                    rs.push(img.rgba[idx]);
                    gs.push(img.rgba[idx + 1]);
                    bs.push(img.rgba[idx + 2]);
                }
            }
            rs.sort_unstable();
            gs.sort_unstable();
            bs.sort_unstable();
            let pct_idx = ((rs.len() - 1) * 88) / 100;
            grid[gy * gw + gx] = [
                rs[pct_idx] as f32,
                gs[pct_idx] as f32,
                bs[pct_idx] as f32,
            ];
        }
    }

    let smoothed = box_blur_grid(&grid, gw, gh, BG_BLUR_RADIUS);
    let smoothed = box_blur_grid(&smoothed, gw, gh, BG_BLUR_RADIUS);

    let mut out = vec![255u8; img.rgba.len()];
    let max_gx = (gw - 1) as f32;
    let max_gy = (gh - 1) as f32;

    for y in 0..h {
        let fy = ((y as f32 + 0.5) / BG_BLOCK_SIZE as f32 - 0.5).clamp(0.0, max_gy);
        let y0 = fy.floor() as usize;
        let y1 = (y0 + 1).min(gh - 1);
        let ty = fy - y0 as f32;
        let row = y * w;

        for x in 0..w {
            let fx = ((x as f32 + 0.5) / BG_BLOCK_SIZE as f32 - 0.5).clamp(0.0, max_gx);
            let x0 = fx.floor() as usize;
            let x1 = (x0 + 1).min(gw - 1);
            let tx = fx - x0 as f32;

            let p00 = smoothed[y0 * gw + x0];
            let p10 = smoothed[y0 * gw + x1];
            let p01 = smoothed[y1 * gw + x0];
            let p11 = smoothed[y1 * gw + x1];

            let idx = (row + x) * 4;
            for c in 0..3 {
                let top = p00[c] * (1.0 - tx) + p10[c] * tx;
                let bot = p01[c] * (1.0 - tx) + p11[c] * tx;
                let bg = (top * (1.0 - ty) + bot * ty).max(32.0);
                let normalized = (img.rgba[idx + c] as f32 / bg) * 255.0;
                out[idx + c] = normalized.round().clamp(0.0, 255.0) as u8;
            }
            out[idx + 3] = 255;
        }
    }

    RgbaImage {
        width: img.width,
        height: img.height,
        rgba: out,
    }
}

fn projection_score(points: &[(f32, f32)], angle_deg: f32, bins: usize, half_diag: f32) -> f64 {
    let rad = (-angle_deg).to_radians();
    let sin_a = rad.sin();
    let cos_a = rad.cos();
    let mut hist = vec![0u32; bins];
    let scale = 0.5f32;
    let max_bin = (bins - 1) as isize;

    for &(dx, dy) in points {
        let ry = dx * sin_a + dy * cos_a;
        let b = ((ry + half_diag) * scale).floor() as isize;
        if b >= 0 && b <= max_bin {
            hist[b as usize] += 1;
        }
    }

    hist.into_iter().map(|c| (c as f64) * (c as f64)).sum()
}

/// Estimates the clockwise skew angle in degrees (range `[-10.0, +10.0]`).
///
/// Uses horizontal projection profile variance over interior ink pixels so
/// rotated edge wedges from scanning do not bias the estimate.
pub fn estimate_skew_angle(img: &RgbaImage) -> f32 {
    if img.width < 16 || img.height < 16 {
        return 0.0;
    }

    let w = img.width as usize;
    let h = img.height as usize;
    let step = if w.max(h) >= 800 { 3 } else { 2 };
    let margin_x = w / 16;
    let margin_y = h / 16;
    let cx = w as f32 * 0.5;
    let cy = h as f32 * 0.5;

    let mut points = Vec::new();
    let mut y = margin_y;
    while y < h - margin_y {
        let row = y * w;
        let mut x = margin_x;
        while x < w - margin_x {
            let idx = (row + x) * 4;
            let lum = luminance(img.rgba[idx], img.rgba[idx + 1], img.rgba[idx + 2]);
            if lum < INK_LUMA_THRESHOLD {
                points.push((x as f32 - cx, y as f32 - cy));
            }
            x += step;
        }
        y += step;
    }

    if points.len() < 40 {
        return 0.0;
    }

    let half_diag = ((w * w + h * h) as f32).sqrt() * 0.5;
    let bins = ((half_diag * 2.0 * 0.5).ceil() as usize).max(16);

    let mut best_angle = 0.0f32;
    let mut best_score = -1.0f64;

    for coarse in -20i32..=20 {
        let angle = coarse as f32 * 0.5;
        let score = projection_score(&points, angle, bins, half_diag);
        if score > best_score {
            best_score = score;
            best_angle = angle;
        }
    }

    let mut refined_angle = best_angle;
    for k in -6..=6 {
        let angle = (best_angle + k as f32 * 0.1).clamp(-10.0, 10.0);
        let score = projection_score(&points, angle, bins, half_diag);
        if score > best_score {
            best_score = score;
            refined_angle = angle;
        }
    }

    (refined_angle * 10.0).round() / 10.0
}

/// Rotates `img` clockwise by `angle_deg` around its center with white fill.
pub fn rotate_image_deg(img: &RgbaImage, angle_deg: f32) -> RgbaImage {
    if angle_deg.abs() < 1e-4 || img.width == 0 || img.height == 0 {
        return img.clone();
    }

    let w = img.width as usize;
    let h = img.height as usize;
    let cx = (w - 1) as f32 * 0.5;
    let cy = (h - 1) as f32 * 0.5;
    let rad = (-angle_deg).to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let max_x = (w - 1) as f32;
    let max_y = (h - 1) as f32;

    let mut out = vec![255u8; img.rgba.len()];
    for y in 0..h {
        let dy = y as f32 - cy;
        let dst_row = y * w;
        for x in 0..w {
            let dx = x as f32 - cx;
            let sx = dx * cos_a - dy * sin_a + cx;
            let sy = dx * sin_a + dy * cos_a + cy;

            if sx < 0.0 || sy < 0.0 || sx > max_x || sy > max_y {
                continue;
            }

            let x0 = sx.floor() as usize;
            let y0 = sy.floor() as usize;
            let x1 = (x0 + 1).min(w - 1);
            let y1 = (y0 + 1).min(h - 1);
            let fx = sx - x0 as f32;
            let fy = sy - y0 as f32;

            let i00 = (y0 * w + x0) * 4;
            let i10 = (y0 * w + x1) * 4;
            let i01 = (y1 * w + x0) * 4;
            let i11 = (y1 * w + x1) * 4;
            let dst = (dst_row + x) * 4;

            for c in 0..3 {
                let top = img.rgba[i00 + c] as f32 * (1.0 - fx) + img.rgba[i10 + c] as f32 * fx;
                let bot = img.rgba[i01 + c] as f32 * (1.0 - fx) + img.rgba[i11 + c] as f32 * fx;
                let val = top * (1.0 - fy) + bot * fy;
                out[dst + c] = val.round().clamp(0.0, 255.0) as u8;
            }
            out[dst + 3] = 255;
        }
    }

    RgbaImage {
        width: img.width,
        height: img.height,
        rgba: out,
    }
}

/// Normalizes illumination, estimates clockwise scan skew, and counter-rotates.
pub fn deskew_and_normalize(img: &RgbaImage) -> DeskewResult {
    let normalized = normalize_illumination(img);
    let angle = estimate_skew_angle(&normalized);
    if angle.abs() < MIN_DESKEW_DEG {
        return DeskewResult {
            image: normalized,
            deskew_deg: 0.0,
        };
    }

    let corrected = rotate_image_deg(&normalized, -angle);
    DeskewResult {
        image: corrected,
        deskew_deg: angle,
    }
}

/// Shifts `candidate` by `(dx, dy)` pixels with opaque white fill.
pub fn shift_image(img: &RgbaImage, dx: i32, dy: i32) -> RgbaImage {
    if dx == 0 && dy == 0 {
        return img.clone();
    }

    let w = img.width as i32;
    let h = img.height as i32;
    let mut out = vec![255u8; img.rgba.len()];
    for y in 0..h {
        let sy = y - dy;
        if sy < 0 || sy >= h {
            continue;
        }
        let dst_row = y as usize * img.width as usize;
        let src_row = sy as usize * img.width as usize;
        for x in 0..w {
            let sx = x - dx;
            if sx < 0 || sx >= w {
                continue;
            }
            let src = (src_row + sx as usize) * 4;
            let dst = (dst_row + x as usize) * 4;
            out[dst..dst + 4].copy_from_slice(&img.rgba[src..src + 4]);
        }
    }

    RgbaImage {
        width: img.width,
        height: img.height,
        rgba: out,
    }
}

/// Aligns `candidate` to `reference` via coarse-to-fine ink overlap maximization.
///
/// Returns `(aligned_candidate, shift_x, shift_y)` where positive shifts move
/// `candidate` right/down.
pub fn align_translation(
    reference: &RgbaImage,
    candidate: &RgbaImage,
    max_shift: i32,
) -> (RgbaImage, i32, i32) {
    let w = reference.width.min(candidate.width) as usize;
    let h = reference.height.min(candidate.height) as usize;
    if w < 16 || h < 16 || max_shift <= 0 {
        return (candidate.clone(), 0, 0);
    }

    let ref_ink: Vec<bool> = (0..h)
        .flat_map(|y| {
            (0..w).map(move |x| {
                let idx = (y * reference.width as usize + x) * 4;
                luminance(
                    reference.rgba[idx],
                    reference.rgba[idx + 1],
                    reference.rgba[idx + 2],
                ) < INK_LUMA_THRESHOLD
            })
        })
        .collect();
    let cand_ink: Vec<bool> = (0..h)
        .flat_map(|y| {
            (0..w).map(move |x| {
                let idx = (y * candidate.width as usize + x) * 4;
                luminance(
                    candidate.rgba[idx],
                    candidate.rgba[idx + 1],
                    candidate.rgba[idx + 2],
                ) < INK_LUMA_THRESHOLD
            })
        })
        .collect();

    let overlap_score = |dx: i32, dy: i32, step: usize| -> u64 {
        let mut hits = 0u64;
        let mut y = 0usize;
        while y < h {
            let sy = y as i32 - dy;
            if sy >= 0 && (sy as usize) < h {
                let rrow = y * w;
                let crow = sy as usize * w;
                let mut x = 0usize;
                while x < w {
                    let sx = x as i32 - dx;
                    if sx >= 0
                        && (sx as usize) < w
                        && ref_ink[rrow + x]
                        && cand_ink[crow + sx as usize]
                    {
                        hits += 1;
                    }
                    x += step;
                }
            }
            y += step;
        }
        hits
    };

    let mut best_dx = 0;
    let mut best_dy = 0;
    let mut best_score = overlap_score(0, 0, 4);

    let mut dy = -max_shift;
    while dy <= max_shift {
        let mut dx = -max_shift;
        while dx <= max_shift {
            let s = overlap_score(dx, dy, 4);
            if s > best_score {
                best_score = s;
                best_dx = dx;
                best_dy = dy;
            }
            dx += 4;
        }
        dy += 4;
    }

    let c_dx = best_dx;
    let c_dy = best_dy;
    let mut fine_score = overlap_score(c_dx, c_dy, 2);
    for dy in (c_dy - 3).max(-max_shift)..=(c_dy + 3).min(max_shift) {
        for dx in (c_dx - 3).max(-max_shift)..=(c_dx + 3).min(max_shift) {
            let s = overlap_score(dx, dy, 2);
            if s > fine_score {
                fine_score = s;
                best_dx = dx;
                best_dy = dy;
            }
        }
    }

    let shifted = shift_image(candidate, best_dx, best_dy);
    (shifted, best_dx, best_dy)
}
