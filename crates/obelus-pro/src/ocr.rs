//! Local Tesseract CLI subprocess runner and TSV word-box parser.

use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use obelus_core::contracts::WordBox;

use crate::error::{ProError, ProResult};
use crate::image::{encode_png_rgba, RgbaImage};

const EXPECTED_HEADER_COLUMNS: usize = 12;
const POLL_INTERVAL_MS: u64 = 15;

/// Runtime configuration for local Tesseract OCR invocation.
#[derive(Debug, Clone)]
pub struct OcrConfig {
    pub binary: String,
    pub lang: String,
    pub psm: u8,
    pub timeout_ms: u64,
    pub min_confidence: f32,
}

impl Default for OcrConfig {
    fn default() -> Self {
        Self {
            binary: "tesseract".to_string(),
            lang: "eng".to_string(),
            psm: 6,
            timeout_ms: 15_000,
            min_confidence: 0.0,
        }
    }
}

/// Parses Tesseract TSV output into normalized [`WordBox`] entries.
///
/// Scales confidence from `0..=100` to `0.0..=1.0` and skips non-word layout
/// rows, negative confidence values, empty tokens, and tokens below `min_confidence`.
pub fn parse_tesseract_tsv(tsv: &str, page: u32, min_confidence: f32) -> ProResult<Vec<WordBox>> {
    let mut lines = tsv.lines();
    let header = lines
        .next()
        .ok_or_else(|| ProError::MalformedTsv("empty TSV output".to_string()))?;
    let cols: Vec<&str> = header.split('\t').collect();
    if cols.len() < EXPECTED_HEADER_COLUMNS || cols[0] != "level" || cols[11] != "text" {
        return Err(ProError::MalformedTsv(format!(
            "unexpected header columns: {header}"
        )));
    }

    let mut words = Vec::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() < EXPECTED_HEADER_COLUMNS {
            continue;
        }
        if fields[0] != "5" {
            continue;
        }

        let text = fields[11..].join("\t");
        let trimmed = text.trim();
        if trimmed.is_empty() {
            continue;
        }

        let raw_conf: f32 = match fields[10].parse::<f32>() {
            Ok(v) if v >= 0.0 && v.is_finite() => v,
            _ => continue,
        };
        let confidence = (raw_conf / 100.0).clamp(0.0, 1.0);
        if confidence < min_confidence {
            continue;
        }

        let x: f32 = fields[6]
            .parse()
            .map_err(|e| ProError::MalformedTsv(format!("invalid left coord: {e}")))?;
        let y: f32 = fields[7]
            .parse()
            .map_err(|e| ProError::MalformedTsv(format!("invalid top coord: {e}")))?;
        let w: f32 = fields[8]
            .parse()
            .map_err(|e| ProError::MalformedTsv(format!("invalid width: {e}")))?;
        let h: f32 = fields[9]
            .parse()
            .map_err(|e| ProError::MalformedTsv(format!("invalid height: {e}")))?;

        words.push(WordBox {
            text: trimmed.to_string(),
            page,
            x,
            y,
            w,
            h,
            confidence,
        });
    }

    Ok(words)
}

/// Runs local Tesseract on `img` using an RAII temporary PNG file and timeout guard.
pub fn run_tesseract_ocr(
    img: &RgbaImage,
    page: u32,
    config: &OcrConfig,
) -> ProResult<Vec<WordBox>> {
    let png_bytes = encode_png_rgba(img)?;
    let mut temp = tempfile::Builder::new()
        .prefix("obelus-ocr-")
        .suffix(".png")
        .tempfile()?;
    io::Write::write_all(&mut temp, &png_bytes)?;
    let temp_path = temp.path().to_path_buf();

    let mut child = match Command::new(&config.binary)
        .arg(&temp_path)
        .arg("stdout")
        .arg("-l")
        .arg(&config.lang)
        .arg("--psm")
        .arg(config.psm.to_string())
        .arg("tsv")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Err(ProError::TesseractUnavailable(config.binary.clone()));
        }
        Err(e) => return Err(ProError::Io(e)),
    };

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let stdout_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stdout_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut pipe) = stderr_pipe {
            let _ = pipe.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_millis(config.timeout_ms.max(1));
    let status = loop {
        match child.try_wait()? {
            Some(status) => break status,
            None => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(ProError::OcrTimeout {
                        timeout_ms: config.timeout_ms,
                    });
                }
                thread::sleep(Duration::from_millis(POLL_INTERVAL_MS));
            }
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    if !status.success() {
        return Err(ProError::OcrFailed {
            exit_code: status.code(),
            stderr: String::from_utf8_lossy(&stderr).trim().to_string(),
        });
    }

    let tsv = String::from_utf8_lossy(&stdout);
    parse_tesseract_tsv(&tsv, page, config.min_confidence)
}
