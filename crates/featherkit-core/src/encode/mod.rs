//! Encoders, decoders, and parsers (Base64, URL, HTML, GZip, JWT, QR, Escape, X.509).

pub mod asn1;
pub mod base64;
pub mod base64_image;
pub mod escape;
pub mod gzip;
pub mod html;
pub mod jwt;
mod jwt_asymmetric;
pub mod qr;
pub mod qr_decode;
pub mod qr_template;
pub mod url;
pub mod x509;
