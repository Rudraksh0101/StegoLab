//! Video steganography module boundary.
//!
//! Planned implementation: frame extraction/selection through FFmpeg at the
//! Python orchestration layer, with Rust operating on decoded frame buffers.
//! Container remuxing and audio-track preservation are not implemented here.

use crate::error::StegoError;

pub fn encode(_video_bytes: &[u8], _payload: &[u8]) -> Result<Vec<u8>, StegoError> {
    Err(StegoError::UnsupportedMedia("video embedding (frame-based)"))
}

pub fn decode(_video_bytes: &[u8]) -> Result<Vec<u8>, StegoError> {
    Err(StegoError::UnsupportedMedia("video extraction (frame-based)"))
}
