use thiserror::Error;

#[derive(Debug, Error)]
pub enum StegoError {
    #[error("image decoding failed: {0}")]
    Image(#[from] image::ImageError),
    #[error("invalid steganography header")]
    InvalidHeader,
    #[error("payload is too large for this image (capacity: {capacity} bytes, requested: {requested} bytes)")]
    InsufficientCapacity { capacity: usize, requested: usize },
    #[error("embedded payload is incomplete or corrupted")]
    TruncatedPayload,
    #[error("payload checksum verification failed")]
    ChecksumMismatch,
    #[error("dimension or capacity calculation overflow")]
    CapacityOverflow,
    #[error("this media backend is not implemented yet: {0}")]
    UnsupportedMedia(&'static str),
}
