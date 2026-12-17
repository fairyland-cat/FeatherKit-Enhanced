//! FeatherKit GUI crate built on CPUI.

pub mod actions;
pub mod app;
pub mod i18n;
pub mod registry;
pub mod settings;
pub mod shell;
pub mod theme;
pub mod tools;
pub mod updater;
pub mod widgets;

pub use app::{FeatherKit, Page, TabKey};
