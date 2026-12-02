//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Barcode`], [`crate::Symbology`]) never depends on it.

mod config;
mod provider;
mod response;
#[cfg(feature = "minijinja")]
mod view;

pub use config::BarcodeConfig;
pub use provider::{BarcodeFactory, BarcodeServiceProvider};
