//! QR code decoding from PNG or raw RGBA image buffers.
//!
//! Pure-logic counterpart of [`super::qr`] generation: turns an image into the text payload(s)
//! encoded in any QR codes it contains. Uses `quircs` (a pure-Rust port of quirc) so the core
//! crate stays free of UI and heavyweight image-codec dependencies — PNG decoding reuses the
//! `png` crate already present for encoding.

use quircs::Quirc;

use super::qr::QrEcLevel;
use crate::{CoreError, CoreResult};

/// Upper bound on decoded image pixels (guards against memory exhaustion from hostile input).
const MAX_DECODE_PIXELS: usize = 16_000_000;
/// Upper bound on the number of QR codes returned from a single image.
const MAX_CODES: usize = 16;

/// A single decoded QR code payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedQr {
    /// Decoded payload text.
    pub text: String,
    /// Error-correction level reported by the symbol, if recognized.
    pub ec_level: Option<QrEcLevel>,
}

/// Converts an RGBA8 buffer to a single-channel grayscale buffer using the standard Rec. 601
/// luma weights. Fully opaque and transparent pixels are treated the same (alpha is ignored),
/// which is what QR scanning needs for screenshots pasted from the clipboard.
fn rgba_to_gray(width: usize, height: usize, rgba: &[u8]) -> CoreResult<Vec<u8>> {
    let needed = width
        .checked_mul(height)
        .and_then(|p| p.checked_mul(4))
        .ok_or_else(|| CoreError::invalid_input("Image dimensions overflow"))?;
    if rgba.len() < needed {
        return Err(CoreError::invalid_input(
            "RGBA buffer is smaller than the declared size",
        ));
    }
    let mut gray = Vec::with_capacity(width * height);
    for pixel in rgba[..needed].as_chunks::<4>().0 {
        let r = pixel[0] as u32;
        let g = pixel[1] as u32;
        let b = pixel[2] as u32;
        let luma = (r * 299 + g * 587 + b * 114) / 1000;
        gray.push(luma as u8);
    }
    Ok(gray)
}

/// Runs QR detection/decoding over a grayscale buffer and returns every decoded code.
fn decode_gray(width: usize, height: usize, gray: &[u8]) -> CoreResult<Vec<DecodedQr>> {
    if width == 0 || height == 0 {
        return Err(CoreError::invalid_input("Image has zero dimensions"));
    }
    if width
        .checked_mul(height)
        .is_none_or(|p| p > MAX_DECODE_PIXELS)
    {
        return Err(CoreError::invalid_input("Image is too large to decode"));
    }

    let mut decoder = Quirc::default();
    let mut out = Vec::new();
    for code in decoder.identify(width, height, gray) {
        let code = match code {
            Ok(code) => code,
            Err(_) => continue,
        };
        let data = match code.decode() {
            Ok(data) => data,
            Err(_) => continue,
        };
        let text = String::from_utf8_lossy(&data.payload).into_owned();
        if text.is_empty() {
            continue;
        }
        // quircs::EccLevel discriminants: M=0, L=1, H=2, Q=3.
        let ec_level = match data.ecc_level {
            quircs::EccLevel::M => Some(QrEcLevel::Medium),
            quircs::EccLevel::L => Some(QrEcLevel::Low),
            quircs::EccLevel::H => Some(QrEcLevel::High),
            quircs::EccLevel::Q => Some(QrEcLevel::Quartile),
        };
        out.push(DecodedQr { text, ec_level });
        if out.len() >= MAX_CODES {
            break;
        }
    }
    Ok(out)
}

/// Decodes QR codes from a raw RGBA8 buffer (a screenshot captured to the clipboard).
pub fn decode_qr_from_rgba(width: u32, height: u32, rgba: &[u8]) -> CoreResult<Vec<DecodedQr>> {
    let gray = rgba_to_gray(width as usize, height as usize, rgba)?;
    decode_gray(width as usize, height as usize, &gray)
}

/// Decodes QR codes from PNG bytes (a screenshot saved as a file or copied as an image).
pub fn decode_qr_from_png(png: &[u8]) -> CoreResult<Vec<DecodedQr>> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png));
    // Normalize every color type / bit depth to 8-bit channels so the buffer layout below
    // is predictable. EXPAND turns indexed and sub-8-bit grayscale into RGB/gray; STRIP_16
    // brings 16-bit samples down to 8.
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| CoreError::invalid_input(format!("Invalid PNG: {e}")))?;
    let (width, height) = (reader.info().width as usize, reader.info().height as usize);
    if width == 0
        || height == 0
        || width
            .checked_mul(height)
            .is_none_or(|p| p > MAX_DECODE_PIXELS)
    {
        return Err(CoreError::invalid_input(
            "Image dimensions are invalid or too large",
        ));
    }
    let mut buf = vec![
        0u8;
        reader
            .output_buffer_size()
            .ok_or_else(|| CoreError::invalid_input("Invalid PNG buffer"))?
    ];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| CoreError::invalid_input(format!("Damaged PNG: {e}")))?;
    let bytes_per_pixel = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => {
            return Err(CoreError::unsupported("Indexed PNG could not be expanded"));
        }
    };
    let rgba = expand_to_rgba(&buf[..info.buffer_size()], bytes_per_pixel, info.color_type);
    let gray = rgba_to_gray(width, height, &rgba)?;
    decode_gray(width, height, &gray)
}

/// Expands normalized PNG pixels into RGBA8.
fn expand_to_rgba(data: &[u8], bytes_per_pixel: usize, color_type: png::ColorType) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((data.len() / bytes_per_pixel) * 4);
    for pixel in data.chunks_exact(bytes_per_pixel) {
        match color_type {
            png::ColorType::Grayscale => {
                let g = pixel[0];
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
            png::ColorType::Rgb => {
                rgba.extend_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
            }
            png::ColorType::GrayscaleAlpha => {
                let g = pixel[0];
                rgba.extend_from_slice(&[g, g, g, pixel[1]]);
            }
            png::ColorType::Rgba => {
                rgba.extend_from_slice(pixel);
            }
            png::ColorType::Indexed => {}
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encode::qr::{encode_rgba_png, generate_qr};

    #[test]
    fn decode_from_rgba_roundtrip() {
        let img = generate_qr("https://cpui.io/qr-decode-test", QrEcLevel::Medium, 256, 4).unwrap();
        let decoded = decode_qr_from_rgba(img.size, img.size, &img.rgba).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].text, "https://cpui.io/qr-decode-test");
    }

    #[test]
    fn decode_from_png_roundtrip() {
        let img = generate_qr("QR_PNG_ROUNDTRIP_12345", QrEcLevel::High, 256, 4).unwrap();
        let png = encode_rgba_png(img.size, img.size, &img.rgba).unwrap();
        let decoded = decode_qr_from_png(&png).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].text, "QR_PNG_ROUNDTRIP_12345");
    }

    #[test]
    fn invalid_png_is_rejected() {
        assert!(decode_qr_from_png(b"not a png").is_err());
    }

    #[test]
    fn short_rgba_buffer_is_rejected() {
        assert!(decode_qr_from_rgba(32, 32, &[0u8; 16]).is_err());
    }

    #[test]
    fn blank_image_has_no_codes() {
        let decoded = decode_qr_from_rgba(128, 128, &vec![255u8; 128 * 128 * 4]).unwrap();
        assert!(decoded.is_empty());
    }
}
