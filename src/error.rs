use thiserror::Error;

use crate::options::Symbology;

/// Everything that can go wrong while encoding or rendering a barcode.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The data contains a character the symbology cannot encode.
    #[error("{symbology} cannot encode the character [{character}] at position {position}")]
    InvalidCharacter {
        /// The symbology that rejected the data.
        symbology: Symbology,
        /// The offending character.
        character: char,
        /// Its zero-based position in the data.
        position: usize,
    },

    /// The data has a length the symbology does not allow.
    #[error("{symbology} data has {length} characters, expected {expected}")]
    InvalidLength {
        /// The symbology that rejected the data.
        symbology: Symbology,
        /// The length that was given.
        length: usize,
        /// A description of the accepted lengths.
        expected: &'static str,
    },

    /// The check digit in the data does not match the one computed from the other digits.
    #[error("{symbology} check digit is {actual}, expected {expected}")]
    Checksum {
        /// The symbology that rejected the data.
        symbology: Symbology,
        /// The check digit computed from the data.
        expected: u8,
        /// The check digit found in the data.
        actual: u8,
    },

    /// The encoder library rejected data that passed this crate's checks.
    #[error("could not encode the barcode: {0}")]
    Encode(String),

    /// A color string was not `#rgb`, `#rrggbb` or `#rrggbbaa`.
    #[error("invalid color [{0}], use #rgb, #rrggbb or #rrggbbaa")]
    InvalidColor(String),

    /// An option value (symbology name) was not recognised.
    #[error("unknown {option} [{value}]")]
    InvalidOption {
        /// The option name, such as `barcode type`.
        option: &'static str,
        /// The rejected value.
        value: String,
    },

    /// The requested image would be unreasonably large.
    #[error("the {width} x {height} pixel image is too large")]
    TooLarge {
        /// The image width in pixels.
        width: u64,
        /// The image height in pixels.
        height: u64,
    },

    /// The symbology needs a cargo feature that is turned off.
    #[error("{symbology} needs the [{feature}] cargo feature of laravel-barcode")]
    FeatureDisabled {
        /// The symbology that cannot be encoded.
        symbology: Symbology,
        /// The cargo feature that provides it.
        feature: &'static str,
    },

    /// A file could not be written.
    #[error("could not write the file: {0}")]
    Io(String),

    /// The PNG encoder failed.
    #[error("could not write the PNG: {0}")]
    Png(String),
}

/// A specialised `Result` for this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
