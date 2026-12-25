//! Safe RGBA image decoding, encoding, cropping, and `obelus-core` interop.

use obelus_core::contracts::Rect;
use obelus_core::heatmap::RasterFrame;

use crate::error::{ProError, ProResult};

const MAX_DIMENSION: u32 = 16_384;
const MAX_PIXELS: usize = 64_000_000;

/// Owned 8-bit sRGB + alpha image buffer.
#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RgbaImage {
    /// Creates a new image buffer filled with `color`.
    pub fn filled(width: u32, height: u32, color: [u8; 4]) -> ProResult<Self> {
        let len = validate_dims(width, height)?;
        let mut rgba = Vec::with_capacity(len);
        for _ in 0..(len / 4) {
            rgba.extend_from_slice(&color);
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    /// Borrows this buffer as an [`obelus_core::heatmap::RasterFrame`].
    pub fn as_frame(&self) -> RasterFrame<'_> {
        RasterFrame {
            width: self.width,
            height: self.height,
            rgba: &self.rgba,
        }
    }

    /// Reads a pixel at `(x, y)`, returning opaque white when out of bounds.
    #[inline]
    pub fn pixel_or_white(&self, x: u32, y: u32) -> [u8; 4] {
        if x < self.width && y < self.height {
            let idx = ((y * self.width + x) * 4) as usize;
            [
                self.rgba[idx],
                self.rgba[idx + 1],
                self.rgba[idx + 2],
                self.rgba[idx + 3],
            ]
        } else {
            [255, 255, 255, 255]
        }
    }

    /// Crops the image to `rect` expanded by `padding` pixels, clamped to image bounds.
    pub fn crop(&self, rect: Rect, padding: u32) -> Option<Self> {
        if self.width == 0 || self.height == 0 {
            return None;
        }
        if !rect.x.is_finite() || !rect.y.is_finite() || !rect.w.is_finite() || !rect.h.is_finite() {
            return None;
        }
        let pad = padding as f32;
        let x0 = (rect.x - pad).floor().clamp(0.0, self.width as f32) as u32;
        let y0 = (rect.y - pad).floor().clamp(0.0, self.height as f32) as u32;
        let x1 = (rect.x + rect.w.max(0.0) + pad)
            .ceil()
            .clamp(0.0, self.width as f32) as u32;
        let y1 = (rect.y + rect.h.max(0.0) + pad)
            .ceil()
            .clamp(0.0, self.height as f32) as u32;

        if x1 <= x0 || y1 <= y0 {
            return None;
        }

        let cw = x1 - x0;
        let ch = y1 - y0;
        let mut rgba = Vec::with_capacity((cw as usize) * (ch as usize) * 4);
        for y in y0..y1 {
            let start = ((y * self.width + x0) * 4) as usize;
            let end = start + (cw as usize) * 4;
            rgba.extend_from_slice(&self.rgba[start..end]);
        }

        Some(Self {
            width: cw,
            height: ch,
            rgba,
        })
    }
}

fn validate_dims(width: u32, height: u32) -> ProResult<usize> {
    if width == 0 || height == 0 {
        return Err(ProError::InvalidImage(format!(
            "dimensions must be non-zero, got {width}x{height}"
        )));
    }
    if width > MAX_DIMENSION || height > MAX_DIMENSION {
        return Err(ProError::InvalidImage(format!(
            "dimensions {width}x{height} exceed maximum {MAX_DIMENSION}"
        )));
    }
    let pixels = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| ProError::InvalidImage("pixel count overflow".to_string()))?;
    if pixels > MAX_PIXELS {
        return Err(ProError::InvalidImage(format!(
            "pixel count {pixels} exceeds maximum {MAX_PIXELS}"
        )));
    }
    pixels
        .checked_mul(4)
        .ok_or_else(|| ProError::InvalidImage("byte length overflow".to_string()))
}

/// Decodes an 8-bit or 16-bit PNG byte slice into an 8-bit RGBA [`RgbaImage`].
pub fn decode_png_rgba(bytes: &[u8]) -> ProResult<RgbaImage> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder
        .read_info()
        .map_err(|e| ProError::PngCodec(e.to_string()))?;

    let info = reader.info();
    let _expected = validate_dims(info.width, info.height)?;

    let mut raw = vec![0u8; reader.output_buffer_size()];
    let out_info = reader
        .next_frame(&mut raw)
        .map_err(|e| ProError::PngCodec(e.to_string()))?;
    raw.truncate(out_info.buffer_size());

    let rgba = match out_info.color_type {
        png::ColorType::Rgba => raw,
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((out_info.width as usize) * (out_info.height as usize) * 4);
            for chunk in raw.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((out_info.width as usize) * (out_info.height as usize) * 4);
            for &g in &raw {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((out_info.width as usize) * (out_info.height as usize) * 4);
            for chunk in raw.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        other => {
            return Err(ProError::PngCodec(format!(
                "unsupported PNG color type: {other:?}"
            )));
        }
    };

    Ok(RgbaImage {
        width: out_info.width,
        height: out_info.height,
        rgba,
    })
}

/// Encodes an [`RgbaImage`] as an 8-bit RGBA PNG byte vector.
pub fn encode_png_rgba(img: &RgbaImage) -> ProResult<Vec<u8>> {
    let expected = validate_dims(img.width, img.height)?;
    if img.rgba.len() != expected {
        return Err(ProError::InvalidImage(format!(
            "expected {expected} RGBA bytes for {}x{}, got {}",
            img.width,
            img.height,
            img.rgba.len()
        )));
    }

    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, img.width, img.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder
            .write_header()
            .map_err(|e| ProError::PngCodec(e.to_string()))?;
        writer
            .write_image_data(&img.rgba)
            .map_err(|e| ProError::PngCodec(e.to_string()))?;
    }
    Ok(out)
}
