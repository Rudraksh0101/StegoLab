//! Image-specific helpers. The first implementation accepts common formats
//! supported by the enabled `image` crate features and emits PNG output.

use image::{DynamicImage, ImageFormat};
use std::io::Cursor;

use crate::error::StegoError;

pub fn decode_rgb(bytes: &[u8]) -> Result<image::RgbImage, StegoError> {
    Ok(image::load_from_memory(bytes)?.to_rgb8())
}

pub fn encode_png(image: image::RgbImage) -> Result<Vec<u8>, StegoError> {
    let mut output = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image).write_to(&mut output, ImageFormat::Png)?;
    Ok(output.into_inner())
}
