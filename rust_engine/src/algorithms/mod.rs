//! Shared algorithm utilities and format constants.

use crate::error::StegoError;

/// Maximum payload bytes after reserving the 48-byte format header.
pub fn capacity_bytes(width: u32, height: u32) -> Result<usize, StegoError> {
    let channels = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(3))
        .ok_or(StegoError::CapacityOverflow)?;
    let total_bytes = channels / 8;
    Ok(total_bytes.saturating_sub(48))
}
