//! Barcodes for [Laravel Rust](https://laravel.com/rust), the counterpart of the PHP package
//! `milon/barcode`: 1D codes, QR code, PDF417 and Data Matrix as SVG, PNG and HTML.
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
//! The bar patterns of Code 128, Code 39, Code 93, EAN, 2 of 5 and Codabar come from the
//! [`barcoders`](https://crates.io/crates/barcoders) crate, QR codes from
//! [`qrcode`](https://crates.io/crates/qrcode), PDF417 and Data Matrix from
//! [`rxing`](https://crates.io/crates/rxing). All other symbologies (EAN supplements, UPC-E, MSI,
//! Code 11, Pharmacode, POSTNET, PLANET, RMS4CC, KIX, Intelligent Mail, GS1-128, extended
//! Code 39) are encoded by this crate from the public specifications. This crate validates the
//! data first (characters, lengths, check digits) and draws the bars itself, so there is no
//! image-processing dependency tree.

mod barcode;
mod base64;
mod draw;
mod encode;
mod error;
mod fourstate;
mod gs1;
mod html;
mod matrix;
mod more;
mod options;
#[cfg(feature = "png")]
mod png;
mod svg;

#[cfg(feature = "laravel")]
pub mod integration;

pub use barcode::Barcode;
pub use encode::Encoded;
pub use error::{Error, Result};
pub use options::{Color, EccLevel, Symbology};

#[cfg(feature = "laravel")]
pub use integration::{BarcodeConfig, BarcodeFactory, BarcodeServiceProvider};
