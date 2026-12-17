use image::{DynamicImage, ImageFormat, Rgb, RgbImage};
use std::io::Cursor;

use stego_core::{decoder::extractor, encoder::lsb};

fn sample_png() -> Vec<u8> {
    let image = RgbImage::from_pixel(128, 128, Rgb([120, 80, 200]));
    let mut cursor = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(image).write_to(&mut cursor, ImageFormat::Png).unwrap();
    cursor.into_inner()
}

#[test]
fn payload_round_trip() {
    let original = sample_png();
    let payload = b"StegoLab Rust engine round-trip test";
    let encoded = lsb::encode(&original, payload).unwrap();
    let decoded = extractor::decode_lsb(&encoded).unwrap();
    assert_eq!(decoded, payload);
}

#[test]
fn rejects_non_stego_image() {
    let original = sample_png();
    assert!(extractor::decode_lsb(&original).is_err());
}
