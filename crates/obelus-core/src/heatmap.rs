//! Deterministic RGBA pixel-delta comparison and heatmap PNG synthesis.

use std::collections::VecDeque;

use crate::contracts::{PageDelta, Rect};
use crate::error::{CoreError, CoreResult};

const MAX_DIMENSION: u32 = 16_384;
const MAX_PIXELS: usize = 64_000_000;
const TILE_SIZE: usize = 8;
const ASPECT_MATCH_TOLERANCE: f64 = 0.05;

/// Raw 8-bit sRGB + alpha raster image buffer.
#[derive(Debug, Clone, Copy)]
pub struct RasterFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub rgba: &'a [u8],
}

/// Thresholding parameters for [`diff_raster_rgba`].
#[derive(Debug, Clone, Copy)]
pub struct RasterDiffConfig {
    /// Minimum per-channel absolute difference to treat a pixel as changed.
    pub channel_threshold: u8,
    /// Minimum changed pixels required for a connected tile region to emit a box.
    pub min_region_pixels: u32,
}

impl Default for RasterDiffConfig {
    fn default() -> Self {
        Self {
            channel_threshold: 24,
            min_region_pixels: 4,
        }
    }
}

fn validate_frame(frame: RasterFrame<'_>) -> CoreResult<usize> {
    if frame.width == 0 || frame.height == 0 {
        return Err(CoreError::InvalidRaster {
            detail: format!(
                "dimensions must be non-zero, got {}x{}",
                frame.width, frame.height
            ),
        });
    }
    if frame.width > MAX_DIMENSION || frame.height > MAX_DIMENSION {
        return Err(CoreError::InvalidRaster {
            detail: format!(
                "dimensions {}x{} exceed maximum {MAX_DIMENSION}",
                frame.width, frame.height
            ),
        });
    }
    let pixels = (frame.width as usize)
        .checked_mul(frame.height as usize)
        .ok_or_else(|| CoreError::InvalidRaster {
            detail: "pixel count overflow".to_string(),
        })?;
    if pixels > MAX_PIXELS {
        return Err(CoreError::InvalidRaster {
            detail: format!("pixel count {pixels} exceeds maximum {MAX_PIXELS}"),
        });
    }
    let expected_len = pixels.checked_mul(4).ok_or_else(|| CoreError::InvalidRaster {
        detail: "byte length overflow".to_string(),
    })?;
    if frame.rgba.len() != expected_len {
        return Err(CoreError::InvalidRaster {
            detail: format!(
                "expected {expected_len} RGBA bytes for {}x{}, got {}",
                frame.width,
                frame.height,
                frame.rgba.len()
            ),
        });
    }
    Ok(expected_len)
}

fn resample_bilinear(src: RasterFrame<'_>, target_w: u32, target_h: u32) -> Vec<u8> {
    let mut out = vec![0u8; (target_w as usize) * (target_h as usize) * 4];
    let sw = src.width as f64;
    let sh = src.height as f64;
    let tw = target_w as f64;
    let th = target_h as f64;

    for ty in 0..target_h {
        let sy = (((ty as f64 + 0.5) * sh / th) - 0.5).clamp(0.0, (src.height - 1) as f64);
        let y0 = sy.floor() as u32;
        let y1 = (y0 + 1).min(src.height - 1);
        let fy = sy - y0 as f64;

        for tx in 0..target_w {
            let sx = (((tx as f64 + 0.5) * sw / tw) - 0.5).clamp(0.0, (src.width - 1) as f64);
            let x0 = sx.floor() as u32;
            let x1 = (x0 + 1).min(src.width - 1);
            let fx = sx - x0 as f64;

            let i00 = ((y0 * src.width + x0) * 4) as usize;
            let i10 = ((y0 * src.width + x1) * 4) as usize;
            let i01 = ((y1 * src.width + x0) * 4) as usize;
            let i11 = ((y1 * src.width + x1) * 4) as usize;
            let dst = ((ty * target_w + tx) * 4) as usize;

            for c in 0..4 {
                let top = src.rgba[i00 + c] as f64 * (1.0 - fx) + src.rgba[i10 + c] as f64 * fx;
                let bot = src.rgba[i01 + c] as f64 * (1.0 - fx) + src.rgba[i11 + c] as f64 * fx;
                let val = top * (1.0 - fy) + bot * fy;
                out[dst + c] = val.round().clamp(0.0, 255.0) as u8;
            }
        }
    }

    out
}

fn luminance(px: [u8; 4]) -> u32 {
    (299u32 * px[0] as u32 + 587u32 * px[1] as u32 + 114u32 * px[2] as u32) / 1000
}

fn pixel_at(rgba: &[u8], frame_w: u32, frame_h: u32, x: u32, y: u32) -> [u8; 4] {
    if x < frame_w && y < frame_h {
        let idx = ((y * frame_w + x) * 4) as usize;
        [rgba[idx], rgba[idx + 1], rgba[idx + 2], rgba[idx + 3]]
    } else {
        [255, 255, 255, 255]
    }
}

fn extract_boxes(
    mask: &[bool],
    width: usize,
    height: usize,
    min_region_pixels: u32,
) -> Vec<Rect> {
    let tiles_x = width.div_ceil(TILE_SIZE);
    let tiles_y = height.div_ceil(TILE_SIZE);
    let mut tile_counts = vec![0u32; tiles_x * tiles_y];

    for y in 0..height {
        let ty = y / TILE_SIZE;
        let row = y * width;
        for x in 0..width {
            if mask[row + x] {
                let tx = x / TILE_SIZE;
                tile_counts[ty * tiles_x + tx] += 1;
            }
        }
    }

    let mut visited = vec![false; tiles_x * tiles_y];
    let mut boxes = Vec::new();
    let mut queue = VecDeque::new();

    for ty in 0..tiles_y {
        for tx in 0..tiles_x {
            let start = ty * tiles_x + tx;
            if visited[start] || tile_counts[start] == 0 {
                continue;
            }
            visited[start] = true;
            queue.push_back((tx, ty));

            let mut total_pixels = 0u32;
            let mut min_tx = tx;
            let mut max_tx = tx;
            let mut min_ty = ty;
            let mut max_ty = ty;

            while let Some((cx, cy)) = queue.pop_front() {
                total_pixels = total_pixels.saturating_add(tile_counts[cy * tiles_x + cx]);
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
                        if !visited[nidx] && tile_counts[nidx] > 0 {
                            visited[nidx] = true;
                            queue.push_back((nx, ny));
                        }
                    }
                }
            }

            if total_pixels < min_region_pixels {
                continue;
            }

            let px_x0 = min_tx * TILE_SIZE;
            let px_y0 = min_ty * TILE_SIZE;
            let px_x1 = ((max_tx + 1) * TILE_SIZE).min(width);
            let px_y1 = ((max_ty + 1) * TILE_SIZE).min(height);

            let mut bx0 = width;
            let mut by0 = height;
            let mut bx1 = 0usize;
            let mut by1 = 0usize;
            for y in px_y0..px_y1 {
                let row = y * width;
                for x in px_x0..px_x1 {
                    if mask[row + x] {
                        bx0 = bx0.min(x);
                        by0 = by0.min(y);
                        bx1 = bx1.max(x + 1);
                        by1 = by1.max(y + 1);
                    }
                }
            }

            if bx1 > bx0 && by1 > by0 {
                boxes.push(Rect {
                    x: bx0 as f32,
                    y: by0 as f32,
                    w: (bx1 - bx0) as f32,
                    h: (by1 - by0) as f32,
                });
            }
        }
    }

    boxes.sort_by(|a, b| a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x)));
    boxes
}

fn encode_rgba_png(width: u32, height: u32, rgba: &[u8]) -> CoreResult<Vec<u8>> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| CoreError::PngEncode(e.to_string()))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| CoreError::PngEncode(e.to_string()))?;
    }
    Ok(out)
}

/// Computes a pixel-delta [`PageDelta`] and RGBA heatmap PNG for two rasterized pages.
///
/// When dimensions differ with a matching aspect ratio (within 5%), `frame_b` is
/// bilinearly resampled onto `frame_a`'s dimensions. Otherwise both frames are
/// aligned top-left on a union canvas with out-of-bounds pixels treated as white.
pub fn diff_raster_rgba(
    page: u32,
    frame_a: RasterFrame<'_>,
    frame_b: RasterFrame<'_>,
    config: RasterDiffConfig,
) -> CoreResult<PageDelta> {
    validate_frame(frame_a)?;
    validate_frame(frame_b)?;

    let (canvas_w, canvas_h, b_w, b_h, resampled_b): (u32, u32, u32, u32, Option<Vec<u8>>) =
        if frame_a.width == frame_b.width && frame_a.height == frame_b.height {
            (frame_a.width, frame_a.height, frame_b.width, frame_b.height, None)
        } else {
            let aspect_a = frame_a.width as f64 / frame_a.height as f64;
            let aspect_b = frame_b.width as f64 / frame_b.height as f64;
            let rel_diff = (aspect_a - aspect_b).abs() / aspect_a.max(aspect_b);
            if rel_diff <= ASPECT_MATCH_TOLERANCE {
                let scaled = resample_bilinear(frame_b, frame_a.width, frame_a.height);
                (frame_a.width, frame_a.height, frame_a.width, frame_a.height, Some(scaled))
            } else {
                let union_w = frame_a.width.max(frame_b.width);
                let union_h = frame_a.height.max(frame_b.height);
                let union_pixels = (union_w as usize)
                    .checked_mul(union_h as usize)
                    .ok_or_else(|| CoreError::InvalidRaster {
                        detail: "union canvas overflow".to_string(),
                    })?;
                if union_pixels > MAX_PIXELS {
                    return Err(CoreError::InvalidRaster {
                        detail: format!("union canvas {union_w}x{union_h} exceeds pixel limit"),
                    });
                }
                (union_w, union_h, frame_b.width, frame_b.height, None)
            }
        };
    let b_slice: &[u8] = resampled_b.as_deref().unwrap_or(frame_b.rgba);

    let width = canvas_w as usize;
    let height = canvas_h as usize;
    let pixels = width * height;
    let mut heatmap = vec![0u8; pixels * 4];
    let mut removed_mask = vec![false; pixels];
    let mut added_mask = vec![false; pixels];
    let threshold = config.channel_threshold;

    for y in 0..canvas_h {
        let row = y as usize * width;
        for x in 0..canvas_w {
            let pa = pixel_at(frame_a.rgba, frame_a.width, frame_a.height, x, y);
            let pb = pixel_at(b_slice, b_w, b_h, x, y);
            let dr = pa[0].abs_diff(pb[0]);
            let dg = pa[1].abs_diff(pb[1]);
            let db = pa[2].abs_diff(pb[2]);
            let max_d = dr.max(dg).max(db);
            if max_d < threshold {
                continue;
            }

            let idx = row + x as usize;
            let dst = idx * 4;
            let alpha = ((max_d as u16 * 190) / 255).clamp(96, 220) as u8;
            let lum_a = luminance(pa);
            let lum_b = luminance(pb);

            if lum_a < lum_b {
                removed_mask[idx] = true;
                heatmap[dst..dst + 4].copy_from_slice(&[220, 38, 38, alpha]);
            } else if lum_b < lum_a {
                added_mask[idx] = true;
                heatmap[dst..dst + 4].copy_from_slice(&[11, 122, 110, alpha]);
            } else {
                added_mask[idx] = true;
                heatmap[dst..dst + 4].copy_from_slice(&[217, 119, 6, alpha]);
            }
        }
    }

    let removed_boxes = extract_boxes(&removed_mask, width, height, config.min_region_pixels);
    let added_boxes = extract_boxes(&added_mask, width, height, config.min_region_pixels);
    let change_count = (removed_boxes.len() + added_boxes.len()) as u32;
    let heatmap_png = encode_rgba_png(canvas_w, canvas_h, &heatmap)?;

    Ok(PageDelta {
        page,
        deskew_deg: 0.0,
        change_count,
        removed_boxes,
        added_boxes,
        heatmap_png: Some(heatmap_png),
    })
}
