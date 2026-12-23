//! Deterministic SHA-256 content digest helpers.

use core::fmt::Write as _;

use sha2::{Digest, Sha256};

use crate::contracts::FileDigest;

/// Computes the lowercase hexadecimal SHA-256 digest of `bytes`.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let hash = Sha256::digest(bytes);
    let mut hex = String::with_capacity(hash.len() * 2);
    for byte in hash {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Builds a [`FileDigest`] from raw file bytes and a known page count.
pub fn digest_bytes(name: impl Into<String>, bytes: &[u8], page_count: u32) -> FileDigest {
    FileDigest {
        name: name.into(),
        sha256: sha256_hex(bytes),
        byte_len: bytes.len() as u64,
        page_count,
    }
}
