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

/// An encoded barcode: the bar pattern and the text a person can read below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encoded {
    modules: Vec<bool>,
    text: String,
}

impl Encoded {
    /// The pattern, one entry per module (the narrowest bar), `true` for a bar and `false` for a
    /// space. Quiet zones are not included.
    #[must_use]
    pub fn modules(&self) -> &[bool] {
        &self.modules
    }

    /// The human readable text, including any check digit that was computed.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

const CODE39_CHARS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ-. $/+%";
const CODE128_A: char = '\u{00C0}';
const CODE128_B: char = '\u{0181}';
const CODE128_C: char = '\u{0106}';

pub(crate) fn encode(symbology: Symbology, data: &str) -> Result<Encoded> {
    let (pattern, text) = match symbology {
        Symbology::Code128 => code128(symbology, data, None)?,
        Symbology::Code128A => code128(symbology, data, Some(Set::A))?,
        Symbology::Code128B => code128(symbology, data, Some(Set::B))?,
        Symbology::Code128C => code128(symbology, data, Some(Set::C))?,
        Symbology::Code39 | Symbology::Code39Checksum => code39(symbology, data)?,
        Symbology::Code93 => code93(data)?,
        Symbology::Ean13 => ean13(symbology, data, false)?,
        Symbology::UpcA => ean13(symbology, data, true)?,
        Symbology::Ean8 => ean8(data)?,
        Symbology::Itf | Symbology::ItfChecksum => itf(symbology, data)?,
        Symbology::Standard2of5 => standard_2of5(data)?,
        Symbology::Codabar => codabar(data)?,
    };

    Ok(Encoded {
        modules: pattern.into_iter().map(|module| module == 1).collect(),
        text,
    })
}

type Output = (Vec<u8>, String);

fn library(error: barcoders::error::Error) -> Error {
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

    let mut text = upper;

    if symbology == Symbology::Code39Checksum {
        let sum: usize = text.chars().filter_map(|character| CODE39_CHARS.find(character)).sum();
        text.extend(CODE39_CHARS.chars().nth(sum % 43));
    }

    let pattern = Code39::new(&text).map_err(library)?.encode();

    Ok((pattern, text))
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

fn standard_2of5(data: &str) -> Result<Output> {
    let digits = digits(Symbology::Standard2of5, data)?;

    if digits.is_empty() {
        return Err(length(Symbology::Standard2of5, 0, "at least 1 digit"));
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
fn checked_digits(symbology: Symbology, data: &str, base: usize) -> Result<Vec<u8>> {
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

fn digits(symbology: Symbology, data: &str) -> Result<Vec<u8>> {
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

fn ascii(symbology: Symbology, data: &str, limit: u32) -> Result<Vec<char>> {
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

const fn length(symbology: Symbology, length: usize, expected: &'static str) -> Error {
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
