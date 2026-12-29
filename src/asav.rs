use crate::{
    error::{AppError, Result},
    hash::joaat_signed,
};

pub const HDR: usize = 0x170;
const TAG: usize = 32;
const CHECKSUM: usize = 0x160;
const SEED: u32 = 0x4bf672ed;

#[derive(Clone, Debug)]
pub struct SaveInfo {
    pub version: u32,
    pub flags: u32,
    pub timestamp: u64,
    pub title: String,
    pub slot: String,
    pub stored: usize,
    pub checksum_ok: bool,
    pub jsav_size: usize,
    pub progress: Option<u32>,
}

/// Reads the percentage shown by the game's load menu from the ASAV header.
pub fn progress_of(raw: &[u8]) -> Option<u32> {
    let list = u32::from_le_bytes(raw.get(0x154..0x158)?.try_into().ok()?);
    if list != 0 {
        return Some((((list >> 18) & 0x7f) as f32 * 100.0 / 127.0).round() as u32);
    }
    let exact = f32::from_le_bytes(raw.get(0x158..0x15c)?.try_into().ok()?);
    (0.0..=100.0)
        .contains(&exact)
        .then_some(exact.round() as u32)
}

fn u32_at(b: &[u8], o: usize) -> Result<u32> {
    b.get(o..o + 4)
        .ok_or_else(|| AppError::InvalidSave("truncated header".into()))
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
}
fn header_checksum(raw: &[u8]) -> Result<u32> {
    let mut h = raw
        .get(..HDR)
        .ok_or_else(|| AppError::InvalidSave("file is smaller than ASAV header".into()))?
        .to_vec();
    h[CHECKSUM..CHECKSUM + 4].fill(0);
    Ok(joaat_signed(&h, SEED))
}
fn utf16(raw: &[u8]) -> String {
    String::from_utf16_lossy(
        &raw.chunks_exact(2)
            .map(|x| u16::from_le_bytes([x[0], x[1]]))
            .collect::<Vec<_>>(),
    )
    .split('\0')
    .next()
    .unwrap_or("")
    .to_string()
}

pub fn inspect(raw: &[u8]) -> Result<SaveInfo> {
    if raw.len() < HDR || &raw[..4] != b"ASAV" {
        return Err(AppError::InvalidSave(
            "bad ASAV magic or truncated file".into(),
        ));
    }
    if u32_at(raw, 0x14)? as usize != HDR {
        return Err(AppError::InvalidSave("unexpected ASAV header size".into()));
    }
    let stored = u32_at(raw, 0x168)? as usize;
    if stored < HDR + TAG || stored > raw.len() {
        return Err(AppError::InvalidSave(
            "stored length is outside the file".into(),
        ));
    }
    let expected = header_checksum(raw)?;
    let actual = u32_at(raw, CHECKSUM)?;
    if actual != expected {
        return Err(AppError::InvalidSave("header checksum mismatch".into()));
    }
    let slot_bytes = &raw[0x128..0x160];
    let end = slot_bytes
        .iter()
        .position(|b| *b == 0)
        .unwrap_or(slot_bytes.len());
    let compressed = &raw[HDR..stored - TAG];
    if compressed.is_empty() || compressed.len() % 16 != 0 {
        return Err(AppError::InvalidSave(
            "encrypted payload is not a positive AES block sequence".into(),
        ));
    }
    Ok(SaveInfo {
        version: u32_at(raw, 4)?,
        flags: u32_at(raw, 0x10)?,
        timestamp: u64::from_le_bytes(raw[0x20..0x28].try_into().unwrap()),
        title: utf16(&raw[0x28..0x128]),
        slot: String::from_utf8_lossy(&slot_bytes[..end]).into_owned(),
        stored,
        checksum_ok: true,
        jsav_size: compressed.len(),
        progress: progress_of(raw),
    })
}

pub fn validate_basic(raw: &[u8]) -> Result<SaveInfo> {
    let i = inspect(raw)?;
    if i.flags != 0x180 {
        return Err(AppError::InvalidSave(format!(
            "unsupported ASAV flags 0x{:x}",
            i.flags
        )));
    }
    Ok(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_short_input() {
        assert!(inspect(&[0; 32]).is_err());
    }
    #[test]
    fn rejects_wrong_magic() {
        let mut b = vec![0; HDR + 64];
        b[..4].copy_from_slice(b"NOPE");
        assert!(inspect(&b).is_err());
    }
    #[test]
    fn reads_progress_from_list_bits() {
        let mut b = vec![0; HDR + 64];
        b[0x154..0x158].copy_from_slice(&(127u32 << 18).to_le_bytes());
        assert_eq!(progress_of(&b), Some(100));
    }
}
