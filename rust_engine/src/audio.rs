//! Audio steganography module boundary.
//!
//! Planned implementations: PCM WAV LSB embedding/extraction, sample-rate and
//! channel validation, plus perceptual quality tests. No audio codec is
//! implemented in this initial engine release.

use crate::error::StegoError;

pub fn encode(_audio_bytes: &[u8], _payload: &[u8]) -> Result<Vec<u8>, StegoError> {
    Err(StegoError::UnsupportedMedia("audio embedding (WAV/PCM)"))
}

pub fn decode(_audio_bytes: &[u8]) -> Result<Vec<u8>, StegoError> {
    Err(StegoError::UnsupportedMedia("audio extraction (WAV/PCM)"))
}
