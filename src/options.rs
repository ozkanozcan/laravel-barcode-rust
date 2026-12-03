use std::fmt;
use std::str::FromStr;

use crate::error::{Error, Result};

/// An RGBA color. Colors parse from `#rgb`, `#rrggbb` and `#rrggbbaa`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red.
    pub r: u8,
    /// Green.
    pub g: u8,
    /// Blue.
    pub b: u8,
    /// Alpha, `255` is opaque.
    pub a: u8,
}

impl Color {
    /// Opaque black, the default foreground.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white, the default background.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Fully transparent, for a code without background.
    pub const TRANSPARENT: Self = Self::rgba(255, 255, 255, 0);

    /// An opaque color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// A color with alpha.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Parses `#rgb`, `#rrggbb` or `#rrggbbaa` (the `#` is optional).
    ///
    /// # Errors
    ///
    /// [`Error::InvalidColor`] when the string is not a hex color.
    pub fn from_hex(value: &str) -> Result<Self> {
        let invalid = || Error::InvalidColor(value.to_owned());
        let digits = value.trim().trim_start_matches('#');

        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(invalid());
        }

        let pair = |index: usize| u8::from_str_radix(&digits[index * 2..index * 2 + 2], 16).map_err(|_| invalid());
        let single = |index: usize| {
            u8::from_str_radix(&digits[index..=index], 16)
                .map(|digit| digit * 17)
                .map_err(|_| invalid())
        };

        match digits.len() {
            3 => Ok(Self::rgb(single(0)?, single(1)?, single(2)?)),
            6 => Ok(Self::rgb(pair(0)?, pair(1)?, pair(2)?)),
            8 => Ok(Self::rgba(pair(0)?, pair(1)?, pair(2)?, pair(3)?)),
            _ => Err(invalid()),
        }
    }

    pub(crate) const fn is_opaque(self) -> bool {
        self.a == 255
    }

    pub(crate) const fn is_transparent(self) -> bool {
        self.a == 0
    }

    pub(crate) fn rgb_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.is_opaque() {
            write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            write!(f, "#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

impl FromStr for Color {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        Self::from_hex(value)
    }
}

/// The barcode type. Names follow the `milon/barcode` PHP package (`C128`, `EAN13`, `I25`, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Symbology {
    /// Code 128 with automatic character set selection (`C128`). Accepts ASCII 0 to 127.
    #[default]
    Code128,
    /// Code 128, character set A only (`C128A`): digits, capitals, punctuation and control characters.
    Code128A,
    /// Code 128, character set B only (`C128B`): printable ASCII including lowercase.
    Code128B,
    /// Code 128, character set C only (`C128C`): an even number of digits, two per symbol.
    Code128C,
    /// Code 39 (`C39`): digits, capitals, space and `- . $ / + %`. Lowercase is uppercased.
    Code39,
    /// Code 39 with a modulo 43 check character appended (`C39+`).
    Code39Checksum,
    /// Code 93 (`C93`) with its two check characters.
    Code93,
    /// EAN-13 (`EAN13`): 12 digits, or 13 with the check digit.
    Ean13,
    /// EAN-8 (`EAN8`): 7 digits, or 8 with the check digit.
    Ean8,
    /// UPC-A (`UPCA`): 11 digits, or 12 with the check digit.
    UpcA,
    /// Interleaved 2 of 5 (`I25`): an even number of digits.
    Itf,
    /// Interleaved 2 of 5 with a check digit appended (`I25+`): an odd number of digits.
    ItfChecksum,
    /// Standard (industrial) 2 of 5 (`S25`): digits.
    Standard2of5,
    /// Codabar (`CODABAR`): digits and `- $ : / . +`, between a start and a stop character from `A` to `D`.
    /// Without them `A` is used for both.
    Codabar,
    /// Standard 2 of 5 with a check digit appended (`S25+`).
    Standard2of5Checksum,
    /// Extended Code 39 (`C39E`): all 128 ASCII characters, through two-character sequences.
    Code39Extended,
    /// Extended Code 39 with a modulo 43 check character (`C39E+`).
    Code39ExtendedChecksum,
    /// The two digit UPC/EAN supplement (`EAN2`).
    Ean2,
    /// The five digit UPC/EAN supplement (`EAN5`), usually a price.
    Ean5,
    /// UPC-E (`UPCE`): the zero suppressed form of UPC-A.
    UpcE,
    /// MSI Plessey (`MSI`): digits, no check digit.
    Msi,
    /// MSI Plessey with a modulo 11 check digit (`MSI+`).
    MsiChecksum,
    /// Code 11 (`CODE11`): digits and `-`, with the C check (and the K check from 10 digits).
    Code11,
    /// Pharmacode (`PHARMA`): an integer from 3 to 131070.
    Pharmacode,
    /// Two-track Pharmacode (`PHARMA2T`): an integer from 4 to 64570080.
    Pharmacode2Track,
    /// USPS POSTNET (`POSTNET`): ZIP digits, the check digit is added.
    Postnet,
    /// USPS PLANET (`PLANET`): digits, the check digit is added.
    Planet,
    /// Royal Mail 4-State Customer Code (`RMS4CC`): `0-9 A-Z`, start and stop bars and the check
    /// character are added.
    Rms4cc,
    /// Dutch KIX (`KIX`): `0-9 A-Z`, the same bars as RMS4CC without start, stop and check.
    Kix,
    /// USPS Intelligent Mail barcode (`IMB`): 20 digits tracking code, optionally a dash and a
    /// 5, 9 or 11 digit routing code.
    Imb,
    /// GS1-128 (`GS1-128`): Code 128 with FNC1 for GS1 Application Identifiers, given as
    /// `(01)09501101530003(17)140704(10)AB-123`.
    Gs1128,
    /// QR code (`QRCODE`), two-dimensional. Needs the `qrcode` feature.
    QrCode,
    /// PDF417 (`PDF417`), stacked two-dimensional. Needs the `pdf417` feature.
    Pdf417,
    /// Data Matrix ECC 200 (`DATAMATRIX`), two-dimensional. Needs the `datamatrix` feature.
    DataMatrix,
}

/// The error correction level of QR codes (`L` 7 %, `M` 15 %, `Q` 25 %, `H` 30 % of the codewords
/// can be restored).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EccLevel {
    /// About 7 % recoverable.
    L,
    /// About 15 % recoverable.
    #[default]
    M,
    /// About 25 % recoverable.
    Q,
    /// About 30 % recoverable.
    H,
}

impl fmt::Display for EccLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::L => "L",
            Self::M => "M",
            Self::Q => "Q",
            Self::H => "H",
        })
    }
}

impl FromStr for EccLevel {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_uppercase().as_str() {
            "L" => Ok(Self::L),
            "M" => Ok(Self::M),
            "Q" => Ok(Self::Q),
            "H" => Ok(Self::H),
            _ => Err(Error::InvalidOption {
                option: "error correction level",
                value: value.to_owned(),
            }),
        }
    }
}

impl Symbology {
    /// Every symbology, in declaration order. Useful for pickers and exhaustive tests.
    pub const ALL: &'static [Self] = &[
        Self::Code128,
        Self::Code128A,
        Self::Code128B,
        Self::Code128C,
        Self::Code39,
        Self::Code39Checksum,
        Self::Code93,
        Self::Ean13,
        Self::Ean8,
        Self::UpcA,
        Self::Itf,
        Self::ItfChecksum,
        Self::Standard2of5,
        Self::Codabar,
        Self::Standard2of5Checksum,
        Self::Code39Extended,
        Self::Code39ExtendedChecksum,
        Self::Ean2,
        Self::Ean5,
        Self::UpcE,
        Self::Msi,
        Self::MsiChecksum,
        Self::Code11,
        Self::Pharmacode,
        Self::Pharmacode2Track,
        Self::Postnet,
        Self::Planet,
        Self::Rms4cc,
        Self::Kix,
        Self::Imb,
        Self::Gs1128,
        Self::QrCode,
        Self::Pdf417,
        Self::DataMatrix,
    ];

    /// Whether this is a two-dimensional code (QR code, PDF417, Data Matrix), which `$w` and `$h`
    /// of `DNS2D` size per module instead of per bar.
    #[must_use]
    pub const fn is_matrix(self) -> bool {
        matches!(self, Self::QrCode | Self::Pdf417 | Self::DataMatrix)
    }

    /// The short name used by `milon/barcode`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Code128 => "C128",
            Self::Code128A => "C128A",
            Self::Code128B => "C128B",
            Self::Code128C => "C128C",
            Self::Code39 => "C39",
            Self::Code39Checksum => "C39+",
            Self::Code93 => "C93",
            Self::Ean13 => "EAN13",
            Self::Ean8 => "EAN8",
            Self::UpcA => "UPCA",
            Self::Itf => "I25",
            Self::ItfChecksum => "I25+",
            Self::Standard2of5 => "S25",
            Self::Codabar => "CODABAR",
            Self::Standard2of5Checksum => "S25+",
            Self::Code39Extended => "C39E",
            Self::Code39ExtendedChecksum => "C39E+",
            Self::Ean2 => "EAN2",
            Self::Ean5 => "EAN5",
            Self::UpcE => "UPCE",
            Self::Msi => "MSI",
            Self::MsiChecksum => "MSI+",
            Self::Code11 => "CODE11",
            Self::Pharmacode => "PHARMA",
            Self::Pharmacode2Track => "PHARMA2T",
            Self::Postnet => "POSTNET",
            Self::Planet => "PLANET",
            Self::Rms4cc => "RMS4CC",
            Self::Kix => "KIX",
            Self::Imb => "IMB",
            Self::Gs1128 => "GS1-128",
            Self::QrCode => "QRCODE",
            Self::Pdf417 => "PDF417",
            Self::DataMatrix => "DATAMATRIX",
        }
    }
}

impl fmt::Display for Symbology {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Symbology {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        let normal: String = value
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|character| !matches!(character, '-' | '_' | ' '))
            .collect();

        match normal.as_str() {
            "c128" | "code128" => Ok(Self::Code128),
            "c128a" | "code128a" => Ok(Self::Code128A),
            "c128b" | "code128b" => Ok(Self::Code128B),
            "c128c" | "code128c" => Ok(Self::Code128C),
            "c39" | "code39" => Ok(Self::Code39),
            "c39+" | "code39+" | "code39checksum" => Ok(Self::Code39Checksum),
            "c93" | "code93" => Ok(Self::Code93),
            "ean13" | "ean" => Ok(Self::Ean13),
            "ean8" => Ok(Self::Ean8),
            "upca" | "upc" => Ok(Self::UpcA),
            "i25" | "itf" | "interleaved2of5" => Ok(Self::Itf),
            "i25+" | "itf+" | "itfchecksum" => Ok(Self::ItfChecksum),
            "s25" | "standard2of5" | "industrial2of5" => Ok(Self::Standard2of5),
            "s25+" | "standard2of5+" | "standard2of5checksum" => Ok(Self::Standard2of5Checksum),
            "c39e" | "code39e" | "code39extended" => Ok(Self::Code39Extended),
            "c39e+" | "code39e+" | "code39extended+" | "code39extendedchecksum" => Ok(Self::Code39ExtendedChecksum),
            "ean2" => Ok(Self::Ean2),
            "ean5" => Ok(Self::Ean5),
            "upce" => Ok(Self::UpcE),
            "msi" => Ok(Self::Msi),
            "msi+" | "msichecksum" => Ok(Self::MsiChecksum),
            "code11" => Ok(Self::Code11),
            "pharma" | "pharmacode" => Ok(Self::Pharmacode),
            "pharma2t" | "pharmacode2t" | "pharmacode2track" => Ok(Self::Pharmacode2Track),
            "postnet" => Ok(Self::Postnet),
            "planet" => Ok(Self::Planet),
            "rms4cc" | "rm4scc" => Ok(Self::Rms4cc),
            "kix" => Ok(Self::Kix),
            "imb" | "onecode" => Ok(Self::Imb),
            "gs1128" | "ean128" | "ucc128" => Ok(Self::Gs1128),
            "qrcode" | "qr" => Ok(Self::QrCode),
            "pdf417" => Ok(Self::Pdf417),
            "datamatrix" | "dm" => Ok(Self::DataMatrix),
            "codabar" | "nw7" => Ok(Self::Codabar),
            _ => Err(Error::InvalidOption {
                option: "barcode type",
                value: value.to_owned(),
            }),
        }
    }
}
