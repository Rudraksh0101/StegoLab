//! Sequential RGB least-significant-bit encoder.

use sha2::{Digest, Sha256};

use crate::{algorithms, error::StegoError, image};

const MAGIC: &[u8; 8] = b"STEGOR01";
const CHECKSUM_LEN: usize = 32;
const HEADER_LEN: usize = 8 + 8 + CHECKSUM_LEN;

pub fn encode(image_bytes: &[u8], payload: &[u8]) -> Result<Vec<u8>, StegoError> {
    let mut rgb = image::decode_rgb(image_bytes)?;
    let capacity = algorithms::capacity_bytes(rgb.width(), rgb.height())?;
    if payload.len() > capacity {
        return Err(StegoError::InsufficientCapacity { capacity, requested: payload.len() });
    }

    let digest = Sha256::digest(payload);
    let mut packet = Vec::with_capacity(HEADER_LEN + payload.len());
    packet.extend_from_slice(MAGIC);
    packet.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    packet.extend_from_slice(&digest);
    packet.extend_from_slice(payload);

    let raw = rgb.as_mut();
    for (bit_index, bit) in packet.iter().flat_map(|byte| (0..8).rev().map(move |shift| (byte >> shift) & 1)).enumerate() {
        raw[bit_index] = (raw[bit_index] & 0xFE) | bit;
    }
    image::encode_png(rgb)
}

pub(crate) fn header_len() -> usize { HEADER_LEN }
pub(crate) fn magic() -> &'static [u8; 8] { MAGIC }
