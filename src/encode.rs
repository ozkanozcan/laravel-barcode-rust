//! Validation and symbol encoding. The bar patterns come from the `barcoders` crate; everything
//! around them (character checks, check digits, Code 128 character set selection) lives here so
//! that errors are typed and check digits are verified before anything is drawn.

use barcoders::sym::codabar::Codabar;
use barcoders::sym::code39::Code39;
use barcoders::sym::code93::Code93;
use barcoders::sym::code128::Code128;
use barcoders::sym::ean8::EAN8;
use barcoders::sym::ean13::EAN13;
use barcoders::sym::tf::TF;

use crate::error::{Error, Result};
use crate::options::Symbology;

/// An encoded barcode: the bar or module pattern and the text a person can read below it.
///
/// One-dimensional codes are a row of modules ([`modules`](Self::modules), `true` for a bar).
/// Four-state codes (POSTNET, PLANET, RMS4CC, KIX, IMB, PHARMA2T) put one bar in every second
/// module, so [`modules`](Self::modules) marks where the bars are. Two-dimensional codes are a
/// grid stored row by row: [`columns`](Self::columns) modules per row, [`rows`](Self::rows) rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoded {
    modules: Vec<bool>,
    text: String,
    shape: Shape,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Shape {
    /// Full height bars.
    Linear,
    /// One span per module; only modules that hold a bar are drawn.
    Bars(Vec<Span>),
    /// A grid with this many modules per row.
    #[cfg_attr(
        not(any(feature = "qrcode", feature = "pdf417", feature = "datamatrix")),
        allow(dead_code)
    )]
    Matrix { columns: usize },
}

/// The vertical extent of a bar, in twelfths of the bar height counted from the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub(crate) top: u8,
    pub(crate) bottom: u8,
}

impl Span {
    pub(crate) const FULL: Self = Self::new(0, 12);
    pub(crate) const ASCENDER: Self = Self::new(0, 8);
    pub(crate) const DESCENDER: Self = Self::new(4, 12);
    pub(crate) const TRACKER: Self = Self::new(4, 8);
    pub(crate) const SHORT: Self = Self::new(7, 12);
    pub(crate) const UPPER: Self = Self::new(0, 6);
    pub(crate) const LOWER: Self = Self::new(6, 12);

    const fn new(top: u8, bottom: u8) -> Self {
        Self { top, bottom }
    }
}

impl Encoded {
    pub(crate) fn linear(modules: Vec<bool>, text: String) -> Self {
        Self {
            modules,
            text,
            shape: Shape::Linear,
        }
    }

    /// A four-state pattern: bars with their spans, one narrow space between neighbours.
    pub(crate) fn bars(bars: &[Span], text: String) -> Self {
        let mut modules = Vec::with_capacity(bars.len() * 2);
        let mut spans = Vec::with_capacity(bars.len() * 2);

        for (index, bar) in bars.iter().enumerate() {
            if index > 0 {
                modules.push(false);
                spans.push(Span::FULL);
            }

            modules.push(true);
            spans.push(*bar);
        }

        Self {
            modules,
            text,
            shape: Shape::Bars(spans),
        }
    }

    #[cfg_attr(
        not(any(feature = "qrcode", feature = "pdf417", feature = "datamatrix")),
        allow(dead_code)
    )]
    pub(crate) fn matrix(modules: Vec<bool>, columns: usize, text: String) -> Self {
        Self {
            modules,
            text,
            shape: Shape::Matrix { columns },
        }
    }

    pub(crate) const fn shape(&self) -> &Shape {
        &self.shape
    }

    /// The pattern, one entry per module (the narrowest bar), `true` for a bar and `false` for a
    /// space. Quiet zones are not included. For two-dimensional codes the entries are row by row.
    #[must_use]
    pub fn modules(&self) -> &[bool] {
        &self.modules
    }

    /// The human readable text, including any check digit that was computed.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether this is a two-dimensional grid (QR code, PDF417, Data Matrix).
    #[must_use]
    pub const fn is_matrix(&self) -> bool {
        matches!(self.shape, Shape::Matrix { .. })
    }

    /// Modules per row: the pattern length for one-dimensional codes, the grid width for matrices.
    #[must_use]
    pub const fn columns(&self) -> usize {
        match self.shape {
            Shape::Matrix { columns } => columns,
            _ => self.modules.len(),
        }
    }

    /// Rows of modules: 1 for one-dimensional codes, the grid height for matrices.
    #[must_use]
    pub const fn rows(&self) -> usize {
        match self.shape {
            Shape::Matrix { columns } if columns > 0 => self.modules.len() / columns,
            _ => 1,
        }
    }
}

const CODE39_CHARS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";
const CODE128_A: char = '\u{00C0}';
const CODE128_B: char = '\u{0181}';
const CODE128_C: char = '\u{0106}';

pub(crate) fn encode(symbology: Symbology, data: &str, ecc: crate::options::EccLevel) -> Result<Encoded> {
    use crate::{fourstate, gs1, matrix, more};

    let (pattern, text) = match symbology {
        Symbology::Code128 => code128(symbology, data, None)?,
        Symbology::Code128A => code128(symbology, data, Some(Set::A))?,
        Symbology::Code128B => code128(symbology, data, Some(Set::B))?,
        Symbology::Code128C => code128(symbology, data, Some(Set::C))?,
        Symbology::Code39
        | Symbology::Code39Checksum
        | Symbology::Code39Extended
        | Symbology::Code39ExtendedChecksum => code39(symbology, data)?,
        Symbology::Code93 => code93(data)?,
        Symbology::Ean13 => ean13(symbology, data, false)?,
        Symbology::UpcA => ean13(symbology, data, true)?,
        Symbology::Ean8 => ean8(data)?,
        Symbology::Itf | Symbology::ItfChecksum => itf(symbology, data)?,
        Symbology::Standard2of5 | Symbology::Standard2of5Checksum => standard_2of5(symbology, data)?,
        Symbology::Codabar => codabar(data)?,
        Symbology::Ean2 | Symbology::Ean5 => return more::ean_supplement(symbology, data),
        Symbology::UpcE => return more::upc_e(data),
        Symbology::Msi | Symbology::MsiChecksum => return more::msi(symbology, data),
        Symbology::Code11 => return more::code11(data),
        Symbology::Pharmacode => return more::pharmacode(data),
        Symbology::Gs1128 => gs1::encode(data)?,
        Symbology::Pharmacode2Track => return fourstate::pharmacode_two_track(data),
        Symbology::Postnet | Symbology::Planet => return fourstate::postal(symbology, data),
        Symbology::Rms4cc | Symbology::Kix => return fourstate::royal_mail(symbology, data),
        Symbology::Imb => return fourstate::intelligent_mail(data),
        Symbology::QrCode | Symbology::Pdf417 | Symbology::DataMatrix => {
            return matrix::encode(symbology, data, ecc);
        }
    };

    Ok(Encoded::linear(
        pattern.into_iter().map(|module| module == 1).collect(),
        text,
    ))
}

pub(crate) type Output = (Vec<u8>, String);

pub(crate) fn library(error: barcoders::error::Error) -> Error {
    Error::Encode(error.to_string())
}

fn code128(symbology: Symbology, data: &str, forced: Option<Set>) -> Result<Output> {
    let characters = ascii(symbology, data, 0x7F)?;

    if characters.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    let marked = match forced {
        None => auto_code128(&characters),
        Some(set) => {
            for (position, character) in characters.iter().enumerate() {
                if !set.accepts(*character) {
                    return Err(Error::InvalidCharacter {
                        symbology,
                        character: *character,
                        position,
                    });
                }
            }

            if set == Set::C && characters.len() % 2 == 1 {
                return Err(length(symbology, characters.len(), "an even number of digits"));
            }

            std::iter::once(set.marker())
                .chain(characters.iter().copied())
                .collect()
        }
    };

    let pattern = Code128::new(marked).map_err(library)?.encode();
    let text = characters
        .iter()
        .filter(|character| !character.is_ascii_control())
        .collect();

    Ok((pattern, text))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Set {
    A,
    B,
    C,
}

impl Set {
    const fn marker(self) -> char {
        match self {
            Self::A => CODE128_A,
            Self::B => CODE128_B,
            Self::C => CODE128_C,
        }
    }

    const fn accepts(self, character: char) -> bool {
        match self {
            Self::A => (character as u32) < 0x60,
            Self::B => (character as u32) >= 0x20,
            Self::C => character.is_ascii_digit(),
        }
    }
}

/// Picks character sets: set C for long digit runs, otherwise A for control characters and B for
/// the rest. The result is always valid, though not always the shortest possible.
fn auto_code128(characters: &[char]) -> String {
    let mut out = String::new();
    let mut current: Option<Set> = None;
    let mut index = 0;

    while index < characters.len() {
        let run = characters[index..]
            .iter()
            .take_while(|character| character.is_ascii_digit())
            .count();
        let at_start = index == 0;
        let at_end = index + run == characters.len();
        let use_c = (at_start && at_end && run >= 2) || (at_start && run >= 4) || (at_end && run >= 4) || run >= 6;

        if use_c {
            let take = run - run % 2;

            if current != Some(Set::C) {
                out.push(Set::C.marker());
                current = Some(Set::C);
            }

            out.extend(&characters[index..index + take]);
            index += take;
            continue;
        }

        let character = characters[index];
        let needed = match current {
            Some(set @ (Set::A | Set::B)) if set.accepts(character) => set,
            _ if (character as u32) < 0x20 => Set::A,
            _ => Set::B,
        };

        if current != Some(needed) {
            out.push(needed.marker());
            current = Some(needed);
        }

        out.push(character);
        index += 1;
    }

    out
}

fn code39(symbology: Symbology, data: &str) -> Result<Output> {
    let extended = matches!(symbology, Symbology::Code39Extended | Symbology::Code39ExtendedChecksum);
    let checksum = matches!(symbology, Symbology::Code39Checksum | Symbology::Code39ExtendedChecksum);

    if data.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    // What is drawn: the data itself, or for extended Code 39 its two-character expansion.
    let (drawn, mut text) = if extended {
        (extended_code39(symbology, data)?, data.to_owned())
    } else {
        let upper = data.to_ascii_uppercase();

        for (position, character) in upper.chars().enumerate() {
            if !CODE39_CHARS.contains(character) {
                return Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                });
            }
        }

        (upper.clone(), upper)
    };

    let mut drawn = drawn;

    if checksum {
        let sum: usize = drawn.chars().filter_map(|character| CODE39_CHARS.find(character)).sum();
        let check = CODE39_CHARS.chars().nth(sum % 43);

        drawn.extend(check);
        text.extend(check);
    }

    let pattern = Code39::new(&drawn).map_err(library)?.encode();

    Ok((pattern, text))
}

/// Full ASCII Code 39: every character outside the base set becomes a `$`, `%`, `/` or `+` prefix
/// followed by a letter.
fn extended_code39(symbology: Symbology, data: &str) -> Result<String> {
    let mut out = String::with_capacity(data.len() * 2);

    for (position, character) in data.chars().enumerate() {
        let code = u32::from(character);
        let pair = |prefix: char, base: char, offset: u32| {
            char::from_u32(u32::from(base) + offset).map(|letter| [prefix, letter])
        };

        let encoded: Option<[char; 2]> = match code {
            0 => pair('%', 'U', 0),
            1..=26 => pair('$', 'A', code - 1),
            27..=31 => pair('%', 'A', code - 27),
            33..=44 => pair('/', 'A', code - 33),
            47 => pair('/', 'O', 0),
            58 => pair('/', 'Z', 0),
            59..=63 => pair('%', 'F', code - 59),
            64 => pair('%', 'V', 0),
            91..=95 => pair('%', 'K', code - 91),
            96 => pair('%', 'W', 0),
            97..=122 => pair('+', 'A', code - 97),
            123..=127 => pair('%', 'P', code - 123),
            _ => None,
        };

        match encoded {
            Some(chars) => out.extend(chars),
            None if matches!(character, ' ' | '-' | '.' | '0'..='9' | 'A'..='Z') => out.push(character),
            None => {
                return Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                });
            }
        }
    }

    Ok(out)
}

fn code93(data: &str) -> Result<Output> {
    let symbology = Symbology::Code93;
    let upper = data.to_ascii_uppercase();

    if upper.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    for (position, character) in upper.chars().enumerate() {
        if !CODE39_CHARS.contains(character) {
            return Err(Error::InvalidCharacter {
                symbology,
                character,
                position,
            });
        }
    }

    let pattern = Code93::new(&upper).map_err(library)?.encode();

    Ok((pattern, upper))
}

fn ean13(symbology: Symbology, data: &str, upc: bool) -> Result<Output> {
    let digits = checked_digits(symbology, data, if upc { 11 } else { 12 })?;
    let text: String = digits.iter().map(|digit| char::from(b'0' + digit)).collect();
    let library_input = if upc { format!("0{text}") } else { text.clone() };
    let pattern = EAN13::new(library_input).map_err(library)?.encode();

    Ok((pattern, text))
}

fn ean8(data: &str) -> Result<Output> {
    let digits = checked_digits(Symbology::Ean8, data, 7)?;
    let text: String = digits.iter().map(|digit| char::from(b'0' + digit)).collect();
    let pattern = EAN8::new(&text).map_err(library)?.encode();

    Ok((pattern, text))
}

fn itf(symbology: Symbology, data: &str) -> Result<Output> {
    let mut digits = digits(symbology, data)?;

    if symbology == Symbology::ItfChecksum {
        digits.push(gs1_check_digit(&digits));
    }

    if digits.is_empty() || digits.len() % 2 == 1 {
        let expected = if symbology == Symbology::ItfChecksum {
            "an odd number of digits (a check digit is appended)"
        } else {
            "an even number of digits"
        };

        return Err(length(symbology, data.chars().count(), expected));
    }

    let text: String = digits.iter().map(|digit| char::from(b'0' + digit)).collect();
    let pattern = TF::interleaved(&text).map_err(library)?.encode();

    Ok((pattern, text))
}

fn standard_2of5(symbology: Symbology, data: &str) -> Result<Output> {
    let mut digits = digits(symbology, data)?;

    if digits.is_empty() {
        return Err(length(symbology, 0, "at least 1 digit"));
    }

    if symbology == Symbology::Standard2of5Checksum {
        digits.push(gs1_check_digit(&digits));
    }

    let text: String = digits.iter().map(|digit| char::from(b'0' + digit)).collect();
    let pattern = TF::standard(&text).map_err(library)?.encode();

    Ok((pattern, text))
}

fn codabar(data: &str) -> Result<Output> {
    let symbology = Symbology::Codabar;
    let upper = data.to_ascii_uppercase();
    let is_guard = |character: char| matches!(character, 'A'..='D');
    let mut text = upper.clone();

    if upper.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    if !(upper.starts_with(is_guard) && upper.ends_with(is_guard) && upper.chars().count() >= 2) {
        text = format!("A{upper}A");
    }

    let inner_end = text.chars().count() - 1;

    for (position, character) in text.chars().enumerate() {
        let allowed = if position == 0 || position == inner_end {
            is_guard(character)
        } else {
            character.is_ascii_digit() || "-$:/.+".contains(character)
        };

        if !allowed {
            let position = if text == upper {
                position
            } else {
                position.saturating_sub(1)
            };

            return Err(Error::InvalidCharacter {
                symbology,
                character,
                position,
            });
        }
    }

    let pattern = Codabar::new(&text).map_err(library)?.encode();

    Ok((pattern, text))
}

/// Parses digits and, for the EAN family, verifies or appends the check digit. `base` is the
/// number of digits without the check digit.
pub(crate) fn checked_digits(symbology: Symbology, data: &str, base: usize) -> Result<Vec<u8>> {
    let mut digits = digits(symbology, data)?;

    match digits.len() {
        length if length == base => digits.push(gs1_check_digit(&digits)),
        length if length == base + 1 => {
            let expected = gs1_check_digit(&digits[..base]);
            let actual = digits[base];

            if expected != actual {
                return Err(Error::Checksum {
                    symbology,
                    expected,
                    actual,
                });
            }
        }
        length => {
            let expected = match base {
                7 => "7 digits, or 8 with the check digit",
                11 => "11 digits, or 12 with the check digit",
                _ => "12 digits, or 13 with the check digit",
            };

            return Err(Error::InvalidLength {
                symbology,
                length,
                expected,
            });
        }
    }

    Ok(digits)
}

pub(crate) fn digits(symbology: Symbology, data: &str) -> Result<Vec<u8>> {
    data.chars()
        .enumerate()
        .map(|(position, character)| {
            character
                .to_digit(10)
                .filter(|_| character.is_ascii_digit())
                .and_then(|digit| u8::try_from(digit).ok())
                .ok_or(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                })
        })
        .collect()
}

pub(crate) fn ascii(symbology: Symbology, data: &str, limit: u32) -> Result<Vec<char>> {
    data.chars()
        .enumerate()
        .map(|(position, character)| {
            if u32::from(character) <= limit {
                Ok(character)
            } else {
                Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                })
            }
        })
        .collect()
}

/// The GS1 check digit: weights 3, 1, 3, ... from the rightmost data digit.
pub(crate) fn gs1_check_digit(digits: &[u8]) -> u8 {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| u32::from(*digit) * if index % 2 == 0 { 3 } else { 1 })
        .sum();

    u8::try_from((10 - sum % 10) % 10).unwrap_or(0)
}

pub(crate) const fn length(symbology: Symbology, length: usize, expected: &'static str) -> Error {
    Error::InvalidLength {
        symbology,
        length,
        expected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gs1_check_digits_match_known_codes() {
        assert_eq!(gs1_check_digit(&[4, 0, 0, 6, 3, 8, 1, 3, 3, 3, 9, 3]), 1);
        assert_eq!(gs1_check_digit(&[0, 3, 6, 0, 0, 0, 2, 9, 1, 4, 5]), 2);
        assert_eq!(gs1_check_digit(&[9, 6, 3, 8, 5, 0, 7]), 4);
    }

    #[test]
    fn auto_code128_uses_set_c_for_digit_runs() {
        let chars: Vec<char> = "ABC123456XY".chars().collect();

        assert_eq!(auto_code128(&chars), "\u{181}ABC\u{106}123456\u{181}XY");
        assert_eq!(auto_code128(&"1234".chars().collect::<Vec<_>>()), "\u{106}1234");
        assert_eq!(
            auto_code128(&"a\nb".chars().collect::<Vec<_>>()),
            "\u{181}a\u{c0}\n\u{181}b"
        );
    }
}
