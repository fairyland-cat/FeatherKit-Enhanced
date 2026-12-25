//! Pure-logic data processing crate for FeatherKit.
//!
//! This crate intentionally has no dependency on `cpui` so all encoders,
//! converters, formatters, generators, testers, and text utilities remain
//! fast, reusable, and thoroughly unit-testable.

pub mod convert;
pub mod detect;
pub mod encode;
pub mod error;
pub mod format;
pub mod generate;
pub mod graphic;
pub mod highlight;
pub mod testers;
pub mod text;
pub mod update;

pub use error::{CoreError, CoreResult};
