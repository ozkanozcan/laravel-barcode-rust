//! 1D barcodes for [Laravel Rust](https://laravel.com/rust), the counterpart of the PHP package
//! `milon/barcode`.
//!
//! The crate has two layers:
//!
//! - The **core** ([`Barcode`], [`Symbology`], [`Error`]) does not depend on any framework and
//!   compiles with `--no-default-features`. It renders SVG, and PNG with the `png` feature.
//! - The **`laravel` feature** (on by default) adds [`integration`]: the [`BarcodeConfig`] section
//!   (`BARCODE_*` variables), the [`BarcodeServiceProvider`], [`BarcodeFactory`] and response
//!   helpers. The `minijinja` feature adds `barcode(..)` and `barcode_uri(..)` to the
//!   framework's views.
//!
//! ```
//! use laravel_barcode::{Barcode, Error, Symbology};
//!
//! let svg = Barcode::new(Symbology::Ean13).svg("4006381333931").unwrap();
//! assert!(svg.starts_with("<?xml"));
//!
//! // A wrong check digit is a typed error, not a bad barcode.
//! let error = Barcode::new(Symbology::Ean13).svg("4006381333932").unwrap_err();
//! assert!(matches!(error, Error::Checksum { expected: 1, actual: 2, .. }));
//! ```
//!
//! The bar patterns come from the [`barcoders`](https://crates.io/crates/barcoders) crate. This
//! crate validates the data first (characters, lengths, check digits), picks Code 128 character
//! sets automatically and draws the bars itself, so there is no image-processing dependency tree.

mod barcode;
mod base64;
mod encode;
mod error;
mod options;
#[cfg(feature = "png")]
mod png;
mod svg;

#[cfg(feature = "laravel")]
pub mod integration;

pub use barcode::Barcode;
pub use encode::Encoded;
pub use error::{Error, Result};
pub use options::{Color, Symbology};

#[cfg(feature = "laravel")]
pub use integration::{BarcodeConfig, BarcodeFactory, BarcodeServiceProvider};
