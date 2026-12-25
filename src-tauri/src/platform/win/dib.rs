use std::io::Cursor;

use image::codecs::bmp::BmpDecoder;
use image::{DynamicImage, ImageFormat};

const BMP_FILE_HEADER_BYTES: usize = 14;

pub struct Png {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Converts the headerless bitmap Windows keeps on the clipboard.
pub fn to_png(dib: &[u8]) -> Option<Png> {
    let decoder = BmpDecoder::new_without_file_header(Cursor::new(dib)).ok()?;
    let image = DynamicImage::from_decoder(decoder).ok()?;
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).ok()?;
    Some(Png { bytes: bytes.into_inner(), width: image.width(), height: image.height() })
}

pub fn from_png(png: &[u8]) -> Option<Vec<u8>> {
    let image = image::load_from_memory_with_format(png, ImageFormat::Png).ok()?;
    let mut bmp = Cursor::new(Vec::new());
    // Many apps ignore or misread alpha in a plain DIB; those that support it read the PNG instead.
    image.to_rgb8().write_to(&mut bmp, ImageFormat::Bmp).ok()?;
    Some(bmp.into_inner().split_off(BMP_FILE_HEADER_BYTES))
}

pub fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let image = image::load_from_memory_with_format(png, ImageFormat::Png).ok()?;
    Some((image.width(), image.height()))
}

#[cfg(test)]
pub fn sample_png() -> Vec<u8> {
    use image::{Rgb, RgbImage};

    let mut image = RgbImage::new(3, 2);
    image.put_pixel(0, 0, Rgb([255, 0, 0]));
    image.put_pixel(2, 1, Rgb([0, 0, 255]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(width: i32, height: i32, compression: u32) -> Vec<u8> {
        let mut dib = Vec::new();
        dib.extend(40u32.to_le_bytes());
        dib.extend(width.to_le_bytes());
        dib.extend(height.to_le_bytes());
        dib.extend(1u16.to_le_bytes());
        dib.extend(32u16.to_le_bytes());
        dib.extend(compression.to_le_bytes());
        dib.extend([0; 20]);
        dib
    }

    fn pixel(png: &Png, x: u32, y: u32) -> [u8; 4] {
        image::load_from_memory(&png.bytes).unwrap().to_rgba8().get_pixel(x, y).0
    }

    #[test]
    fn png_survives_the_round_trip_through_a_dib() {
        let dib = from_png(&sample_png()).unwrap();
        assert_eq!(u32::from_le_bytes(dib[..4].try_into().unwrap()), 40);

        let png = to_png(&dib).unwrap();
        assert_eq!((png.width, png.height), (3, 2));
        assert_eq!(pixel(&png, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&png, 2, 1), [0, 0, 255, 255]);
    }

    #[test]
    fn screenshots_with_an_empty_alpha_channel_stay_visible() {
        let mut dib = header(1, 1, 0);
        dib.extend([10, 20, 30, 0]);
        assert_eq!(pixel(&to_png(&dib).unwrap(), 0, 0), [30, 20, 10, 255]);
    }

    #[test]
    fn reads_bitmaps_with_explicit_colour_masks() {
        let mut dib = header(1, 1, 3);
        for mask in [0x00FF_0000u32, 0x0000_FF00, 0x0000_00FF] {
            dib.extend(mask.to_le_bytes());
        }
        dib.extend([10, 20, 30, 0]);
        assert_eq!(pixel(&to_png(&dib).unwrap(), 0, 0), [30, 20, 10, 255]);
    }

    #[test]
    fn rejects_garbage() {
        assert!(to_png(&[1, 2, 3]).is_none());
        assert!(from_png(&[1, 2, 3]).is_none());
    }
}
