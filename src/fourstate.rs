//! Postal codes made of bars of different heights: POSTNET and PLANET (two heights), the Royal
//! Mail 4-State Customer Code and KIX (four states), the USPS Intelligent Mail barcode (four
//! states, 65 bars) and the two-track Pharmacode.
//!
//! Sources: the USPS-B-3200 specification for the Intelligent Mail barcode, the USPS POSTNET and
//! PLANET definitions, the Royal Mail 4-State Customer Code specification and the Laetus
//! Pharmacode guide.

use std::sync::OnceLock;

use crate::encode::{Encoded, Span, digits, length};
use crate::error::{Error, Result};
use crate::more::pharma_value;
use crate::options::Symbology;

// ---- POSTNET and PLANET -------------------------------------------------------------------------

/// POSTNET bars of the digits 0 to 9 (`1` tall, `0` short). PLANET uses the inverse.
const POSTNET: [[u8; 5]; 10] = [
    [1, 1, 0, 0, 0],
    [0, 0, 0, 1, 1],
    [0, 0, 1, 0, 1],
    [0, 0, 1, 1, 0],
    [0, 1, 0, 0, 1],
    [0, 1, 0, 1, 0],
    [0, 1, 1, 0, 0],
    [1, 0, 0, 0, 1],
    [1, 0, 0, 1, 0],
    [1, 0, 1, 0, 0],
];

/// POSTNET and PLANET: a frame bar, the digits, a check digit that makes the digit sum a multiple
/// of 10 and a closing frame bar. The check digit is always added.
pub(crate) fn postal(symbology: Symbology, data: &str) -> Result<Encoded> {
    let mut digits = digits(symbology, data)?;

    if digits.is_empty() {
        return Err(length(symbology, 0, "at least 1 digit"));
    }

    let sum: u32 = digits.iter().map(|digit| u32::from(*digit)).sum();

    digits.push(u8::try_from((10 - sum % 10) % 10).unwrap_or(0));

    let planet = symbology == Symbology::Planet;
    let mut bars = vec![Span::FULL];

    for digit in &digits {
        for tall in POSTNET[usize::from(*digit)] {
            bars.push(if (tall == 1) != planet { Span::FULL } else { Span::SHORT });
        }
    }

    bars.push(Span::FULL);

    Ok(Encoded::bars(
        &bars,
        digits.iter().map(|digit| char::from(b'0' + digit)).collect(),
    ))
}

// ---- Royal Mail and KIX -------------------------------------------------------------------------

const ROYAL_MAIL_CHARS: &str = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// The two halves of the four bars of a Royal Mail character, as `0011` style patterns ordered by
/// their value 1 to 6.
const HALVES: [u8; 6] = [0b0011, 0b0101, 0b0110, 0b1001, 0b1010, 0b1100];

/// The bars of the character at `index` in the 6 by 6 grid: the row picks the top halves, the
/// column the bottom halves. A bar is full when both halves are long, an ascender when only the
/// top is, a descender when only the bottom is and a tracker when neither is.
fn royal_mail_bars(index: usize) -> [Span; 4] {
    let top = HALVES[index / 6];
    let bottom = HALVES[index % 6];

    std::array::from_fn(|bar| {
        let shift = 3 - bar;

        match ((top >> shift) & 1, (bottom >> shift) & 1) {
            (1, 1) => Span::FULL,
            (1, _) => Span::ASCENDER,
            (_, 1) => Span::DESCENDER,
            _ => Span::TRACKER,
        }
    })
}

pub(crate) fn royal_mail(symbology: Symbology, data: &str) -> Result<Encoded> {
    let upper = data.to_ascii_uppercase();

    if upper.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    let mut indexes = Vec::with_capacity(upper.len() + 1);

    for (position, character) in upper.chars().enumerate() {
        match ROYAL_MAIL_CHARS.find(character) {
            Some(index) => indexes.push(index),
            None => {
                return Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                });
            }
        }
    }

    let mut text = upper;
    let mut bars = Vec::new();

    if symbology == Symbology::Rms4cc {
        let check = royal_mail_check(&indexes);

        indexes.push(check);
        text.extend(ROYAL_MAIL_CHARS.chars().nth(check));
        bars.push(Span::ASCENDER);
    }

    for index in &indexes {
        bars.extend(royal_mail_bars(*index));
    }

    if symbology == Symbology::Rms4cc {
        bars.push(Span::FULL);
    }

    Ok(Encoded::bars(&bars, text))
}

/// The check character: the top and bottom values (1 to 6) of all characters are summed
/// separately modulo 6 and the pair names the character in the grid.
pub(crate) fn royal_mail_check(indexes: &[usize]) -> usize {
    let top: usize = indexes.iter().map(|index| index / 6 + 1).sum();
    let bottom: usize = indexes.iter().map(|index| index % 6 + 1).sum();
    // A sum of 0 modulo 6 is the value 6, the last row or column.
    let row = (top + 5) % 6;
    let column = (bottom + 5) % 6;

    row * 6 + column
}

// ---- Pharmacode two-track -------------------------------------------------------------------------

pub(crate) fn pharmacode_two_track(data: &str) -> Result<Encoded> {
    let symbology = Symbology::Pharmacode2Track;
    let value = pharma_value(symbology, data, 4, 64_570_080, "an integer from 4 to 64570080")?;
    let mut bars = Vec::new();
    let mut rest = value;

    // Bijective base 3, least significant digit first: 1 is a lower bar, 2 an upper bar and 3 a
    // full bar.
    while rest > 0 {
        match rest % 3 {
            0 => {
                bars.push(Span::FULL);
                rest = (rest - 3) / 3;
            }
            1 => {
                bars.push(Span::LOWER);
                rest = (rest - 1) / 3;
            }
            _ => {
                bars.push(Span::UPPER);
                rest = (rest - 2) / 3;
            }
        }
    }

    bars.reverse();

    Ok(Encoded::bars(&bars, value.to_string()))
}

// ---- Intelligent Mail barcode -------------------------------------------------------------------

/// USPS-B-3200 Appendix D Table IV: the position (1 to 130) of each of the 13 bits of the ten
/// characters in the 65 descender and 65 ascender slots.
const BAR_MAP: [u8; 130] = [
    67, 6, 78, 16, 86, 95, 34, 40, 45, 113, 117, 121, 62, 87, 18, 104, 41, 76, 57, 119, 115, 72, 97, 2, 127, 26, 105,
    35, 122, 52, 114, 7, 24, 82, 68, 63, 94, 44, 77, 112, 70, 100, 39, 30, 107, 15, 125, 85, 10, 65, 54, 88, 20, 106,
    46, 66, 8, 116, 29, 61, 99, 80, 90, 37, 123, 51, 25, 84, 129, 56, 4, 109, 96, 28, 36, 47, 11, 71, 33, 102, 21, 9,
    17, 49, 124, 79, 64, 91, 42, 69, 53, 60, 14, 1, 27, 103, 126, 75, 89, 50, 120, 19, 32, 110, 92, 111, 130, 59, 31,
    12, 81, 43, 55, 5, 74, 22, 101, 128, 58, 118, 48, 108, 38, 98, 93, 23, 83, 13, 73, 3,
];

/// The 13 bit words with exactly `ones` bits set, in the order of USPS-B-3200 Appendix D: pairs of
/// a word and its bit reversal first, palindromes filled in from the end.
fn n_of_13(ones: u32, size: usize) -> Vec<u16> {
    let mut table = vec![0_u16; size];
    let (mut low, mut high) = (0, size - 1);

    for word in 0_u16..8192 {
        if word.count_ones() != ones {
            continue;
        }

        let reversed = word.reverse_bits() >> 3;

        if reversed < word {
            continue;
        }

        if reversed == word {
            table[high] = word;
            high = high.saturating_sub(1);
        } else {
            table[low] = word;
            table[low + 1] = reversed;
            low += 2;
        }
    }

    table
}

fn tables() -> &'static (Vec<u16>, Vec<u16>) {
    static TABLES: OnceLock<(Vec<u16>, Vec<u16>)> = OnceLock::new();

    TABLES.get_or_init(|| (n_of_13(5, 1287), n_of_13(2, 78)))
}

/// The 11 bit frame check sequence over the low 102 bits of the number (CRC-11, polynomial
/// `0x0F35`, initial value `0x7FF`).
fn crc11(bytes: &[u8; 13]) -> u16 {
    const POLYNOMIAL: u16 = 0x0F35;

    let mut fcs: u16 = 0x07FF;
    let step = |fcs: &mut u16, data: u16| {
        *fcs = if (*fcs ^ data) & 0x400 != 0 {
            (*fcs << 1) ^ POLYNOMIAL
        } else {
            *fcs << 1
        } & 0x7FF;
    };

    // The first byte only holds 6 bits.
    let mut data = u16::from(bytes[0]) << 5;

    for _ in 2..8 {
        step(&mut fcs, data);
        data <<= 1;
    }

    for byte in &bytes[1..] {
        let mut data = u16::from(*byte) << 3;

        for _ in 0..8 {
            step(&mut fcs, data);
            data <<= 1;
        }
    }

    fcs
}

/// The bar letters (`A` ascender, `D` descender, `F` full, `T` tracker) for a 20 digit tracking
/// code and a routing code of 0, 5, 9 or 11 digits.
pub(crate) fn imb_letters(tracking: &[u8], routing: &[u8]) -> String {
    // Step 1: one big number. The routing code comes first, with an offset that tells the lengths
    // apart, then the tracking code (the barcode identifier digit has base 5).
    let mut value: u128 = routing.iter().fold(0, |value, digit| value * 10 + u128::from(*digit));

    value += match routing.len() {
        0 => 0,
        5 => 1,
        9 => 100_001,
        _ => 1_000_100_001,
    };
    value = value * 10 + u128::from(tracking[0]);
    value = value * 5 + u128::from(tracking[1]);

    for digit in &tracking[2..] {
        value = value * 10 + u128::from(*digit);
    }

    // Step 2: the frame check sequence over 102 bits.
    let masked = value & ((1_u128 << 102) - 1);
    let mut bytes = [0_u8; 13];
    bytes.copy_from_slice(&masked.to_be_bytes()[3..]);
    let fcs = crc11(&bytes);

    // Step 3: ten codewords. The last has base 636, the others base 1365.
    let mut codewords = [0_u32; 10];
    let mut rest = value;

    codewords[9] = u32::try_from(rest % 636).unwrap_or(0);
    rest /= 636;

    for index in (1..9).rev() {
        codewords[index] = u32::try_from(rest % 1365).unwrap_or(0);
        rest /= 1365;
    }

    codewords[0] = u32::try_from(rest).unwrap_or(0);

    // Step 4: hide the FCS in the codewords.
    codewords[9] *= 2;

    if fcs >= 1024 {
        codewords[0] += 659;
    }

    // Step 5: codewords to 13 bit characters, inverted where the FCS bit is set.
    let (five, two) = tables();
    let mut characters = [0_u16; 10];

    for (index, codeword) in codewords.iter().enumerate() {
        let codeword = *codeword as usize;
        let mut character = if codeword < 1287 {
            five[codeword]
        } else {
            two[codeword - 1287]
        };

        if fcs & (1 << index) != 0 {
            character = 0x1FFF - character;
        }

        characters[index] = character;
    }

    // Step 6: spread the bits over the 65 bars.
    let mut slots = [0_u8; 130];

    for (index, character) in characters.iter().enumerate() {
        for bit in 0..13 {
            slots[usize::from(BAR_MAP[13 * index + bit]) - 1] = u8::try_from((character >> bit) & 1).unwrap_or(0);
        }
    }

    (0..65)
        .map(|bar| match (slots[bar + 65], slots[bar]) {
            (1, 1) => 'F',
            (1, _) => 'A',
            (_, 1) => 'D',
            _ => 'T',
        })
        .collect()
}

pub(crate) fn intelligent_mail(data: &str) -> Result<Encoded> {
    let symbology = Symbology::Imb;
    let (tracking, routing) = data.split_once('-').unwrap_or((data, ""));
    let tracking = digits(symbology, tracking)?;
    let routing = digits(symbology, routing)?;

    if tracking.len() != 20 {
        return Err(length(symbology, tracking.len(), "20 digits for the tracking code"));
    }

    if tracking[1] > 4 {
        return Err(Error::InvalidCharacter {
            symbology,
            character: char::from(b'0' + tracking[1]),
            position: 1,
        });
    }

    if !matches!(routing.len(), 0 | 5 | 9 | 11) {
        return Err(length(
            symbology,
            routing.len(),
            "a routing code of 0, 5, 9 or 11 digits",
        ));
    }

    let bars: Vec<Span> = imb_letters(&tracking, &routing)
        .chars()
        .map(|letter| match letter {
            'F' => Span::FULL,
            'A' => Span::ASCENDER,
            'D' => Span::DESCENDER,
            _ => Span::TRACKER,
        })
        .collect();

    Ok(Encoded::bars(&bars, String::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letters(bars: [Span; 4]) -> String {
        bars.iter()
            .map(|bar| match *bar {
                Span::FULL => 'F',
                Span::ASCENDER => 'A',
                Span::DESCENDER => 'D',
                _ => 'T',
            })
            .collect()
    }

    fn digit_vec(text: &str) -> Vec<u8> {
        text.bytes().map(|byte| byte - b'0').collect()
    }

    #[test]
    fn the_n_of_13_tables_match_the_spec_sizes_and_first_entries() {
        let (five, two) = tables();

        assert_eq!((five.len(), two.len()), (1287, 78));
        // USPS-B-3200 Appendix D Table I starts 0x001F, 0x1F00, 0x002F, 0x1E80 and Table II 0x0003, 0x1800.
        assert_eq!(&five[..4], &[0x001F, 0x1F00, 0x002F, 0x1E80]);
        assert_eq!(&two[..2], &[0x0003, 0x1800]);
        assert!(five.iter().all(|word| word.count_ones() == 5));
        assert!(two.iter().all(|word| word.count_ones() == 2));
    }

    #[test]
    fn the_intelligent_mail_example_of_usps_b_3200() {
        // The worked example of USPS-B-3200: barcode id 01, service type 234, mailer id 567094,
        // serial 987654321 and routing code 01234567891.
        assert_eq!(
            imb_letters(&digit_vec("01234567094987654321"), &digit_vec("01234567891")),
            "AADTFFDFTDADTAADAATFDTDDAAADDTDTTDAFADADDDTFFFDDTTTADFAAADFTDAADA"
        );
    }

    #[test]
    fn intelligent_mail_without_routing_code_has_65_bars() {
        let encoded = intelligent_mail("01234567094987654321").unwrap();

        assert_eq!(encoded.modules().iter().filter(|bar| **bar).count(), 65);
        assert_eq!(encoded.modules().len(), 129);
    }

    #[test]
    fn intelligent_mail_rejects_bad_input() {
        assert!(intelligent_mail("0123").is_err(), "tracking code length");
        assert!(intelligent_mail("05234567094987654321").is_err(), "barcode id above 4");
        assert!(intelligent_mail("01234567094987654321-123").is_err(), "routing length");
        assert!(intelligent_mail("0123456709498765432x").is_err(), "not a digit");
    }

    #[test]
    fn royal_mail_characters_follow_the_6_by_6_grid() {
        // Wikipedia / Royal Mail table: 0 TTFF, 1 TDAF, I ATDF, U AADD, Z FFTT.
        for (character, bars) in [
            ('0', "TTFF"),
            ('1', "TDAF"),
            ('I', "ATDF"),
            ('U', "AADD"),
            ('Z', "FFTT"),
        ] {
            let index = ROYAL_MAIL_CHARS.find(character).unwrap();

            assert_eq!(letters(royal_mail_bars(index)), bars, "{character}");
        }
    }

    #[test]
    fn royal_mail_check_character_of_the_royal_mail_example() {
        // BX1 1LT with delivery point suffix 1A has the check character I.
        let indexes: Vec<usize> = "BX11LT1A".chars().map(|c| ROYAL_MAIL_CHARS.find(c).unwrap()).collect();

        assert_eq!(ROYAL_MAIL_CHARS.chars().nth(royal_mail_check(&indexes)), Some('I'));
        assert_eq!(royal_mail(Symbology::Rms4cc, "bx11lt1a").unwrap().text(), "BX11LT1AI");
    }

    #[test]
    fn rms4cc_has_start_and_stop_bars_and_kix_has_not() {
        // 8 characters + check = 9 characters * 4 bars + start + stop = 38 bars, 75 modules.
        assert_eq!(royal_mail(Symbology::Rms4cc, "BX11LT1A").unwrap().modules().len(), 75);
        // KIX: 8 characters * 4 bars = 32 bars, 63 modules.
        assert_eq!(royal_mail(Symbology::Kix, "1231FZ13").unwrap().modules().len(), 63);
        assert!(royal_mail(Symbology::Kix, "12-3").is_err());
    }

    #[test]
    fn postnet_adds_a_check_digit_and_frame_bars() {
        // 55555: digit sum 25, check digit 5.
        let zip = postal(Symbology::Postnet, "55555").unwrap();

        assert_eq!(zip.text(), "555555");
        // frame + 6 digits * 5 bars + frame = 32 bars.
        assert_eq!(zip.modules().len(), 63);
        // ZIP+4: 123456789 -> sum 45 -> check 5. PLANET 12345678901 -> sum 46 -> check 4.
        assert_eq!(postal(Symbology::Postnet, "123456789").unwrap().text(), "1234567895");
        assert_eq!(postal(Symbology::Planet, "12345678901").unwrap().text(), "123456789014");
    }

    #[test]
    fn postnet_digit_patterns_are_two_tall_bars_out_of_five() {
        for (digit, bars) in POSTNET.iter().enumerate() {
            let tall = bars.iter().filter(|bar| **bar == 1).count();

            assert_eq!(tall, 2, "digit {digit}");
        }
    }

    #[test]
    fn planet_is_the_inverse_of_postnet() {
        let postnet = postal(Symbology::Postnet, "5").unwrap();
        let planet = postal(Symbology::Planet, "5").unwrap();

        assert_eq!(postnet.modules(), planet.modules());
        assert_ne!(
            format!("{:?}", postnet.shape()),
            format!("{:?}", planet.shape()),
            "same bars, other heights"
        );
    }

    #[test]
    fn two_track_pharmacode_counts_in_bijective_base_three() {
        // 4 = 1 * 3 + 1: two lower bars. 5 = 1 * 3 + 2: lower, upper. 12 = 1 * 9 + 1 * 3 ... 3 is out of range.
        assert_eq!(pharmacode_two_track("4").unwrap().modules().len(), 3);
        assert!(pharmacode_two_track("3").is_err());
        assert!(pharmacode_two_track("64570081").is_err());
        // 64570080 is sixteen full bars: 16 + 15 spaces.
        assert_eq!(pharmacode_two_track("64570080").unwrap().modules().len(), 31);
    }
}
