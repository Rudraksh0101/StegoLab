//! Reserved for content-adaptive embedding (for example, texture-aware pixel
//! selection). It is intentionally not exposed as a working algorithm yet.
//! A matching deterministic decoder and security evaluation are required
//! before this can safely be enabled.

use crate::error::StegoError;

pub fn encode(_image_bytes: &[u8], _payload: &[u8]) -> Result<Vec<u8>, StegoError> {
    Err(StegoError::UnsupportedMedia("adaptive image embedding is planned, not implemented"))
}
