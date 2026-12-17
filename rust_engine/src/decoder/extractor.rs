//! Header parsing, payload extraction and integrity verification.

use sha2::{Digest, Sha256};

use crate::{algorithms, encoder::lsb, error::StegoError, image};

pub fn decode_lsb(image_bytes: &[u8]) -> Result<Vec<u8>, StegoError> {
    let rgb = image::decode_rgb(image_bytes)?;
    let raw = rgb.as_raw();
    let max_bytes = algorithms::capacity_bytes(rgb.width(), rgb.height())? + lsb::header_len();
    let header = read_bytes(raw, 0, lsb::header_len())?;
    if &header[..8] != lsb::magic() { return Err(StegoError::InvalidHeader); }

    let length = u64::from_be_bytes(header[8..16].try_into().map_err(|_| StegoError::InvalidHeader)?) as usize;
    let total = lsb::header_len().checked_add(length).ok_or(StegoError::CapacityOverflow)?;
    if total > max_bytes { return Err(StegoError::TruncatedPayload); }
    let packet = read_bytes(raw, 0, total)?;
    let expected = &packet[16..48];
    let payload = packet[lsb::header_len()..].to_vec();
    let actual = Sha256::digest(&payload);
    if expected != actual.as_slice() { return Err(StegoError::ChecksumMismatch); }
    Ok(payload)
}

fn read_bytes(raw: &[u8], start: usize, byte_count: usize) -> Result<Vec<u8>, StegoError> {
    let bit_count = byte_count.checked_mul(8).ok_or(StegoError::CapacityOverflow)?;
    let end = start.checked_add(bit_count).ok_or(StegoError::CapacityOverflow)?;
    if end > raw.len() { return Err(StegoError::TruncatedPayload); }
    let mut output = Vec::with_capacity(byte_count);
    for chunk in (start..end).collect::<Vec<_>>().chunks(8) {
        let mut byte = 0u8;
        for &index in chunk { byte = (byte << 1) | (raw[index] & 1); }
        output.push(byte);
    }
    Ok(output)
}
