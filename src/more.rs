//! One-dimensional symbologies that are drawn from this crate's own tables: the UPC/EAN
//! supplements, UPC-E, MSI Plessey, Code 11 and Pharmacode. Every table comes from the public
//! symbology specifications (ISO/IEC 15420, the MSI Plessey and Code 11 definitions and the
//! Laetus Pharmacode guide).

use crate::encode::{Encoded, digits, gs1_check_digit, length};
use crate::error::{Error, Result};
use crate::options::Symbology;

/// UPC/EAN number set A (the "odd parity" or L code), digits 0 to 9.
const SET_A: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011",
];

/// UPC/EAN number set B (the "even parity" or G code), digits 0 to 9.
const SET_B: [&str; 10] = [
    "0100111", "0110011", "0011011", "0100001", "0011101", "0111001", "0000101", "0010001", "0001001", "0010111",
];

/// Turns a string of `0` and `1` into modules.
pub(crate) fn bits(pattern: &str) -> impl Iterator<Item = bool> + '_ {
    pattern.bytes().map(|byte| byte == b'1')
}

/// Turns alternating bar and space widths (`1` narrow, `2` wide, ...) into modules, starting
/// with a bar.
pub(crate) fn widths(pattern: &[u8]) -> impl Iterator<Item = bool> + '_ {
    pattern
        .iter()
        .enumerate()
        .flat_map(|(index, width)| std::iter::repeat_n(index % 2 == 0, usize::from(*width)))
}

fn text_of(digits: &[u8]) -> String {
    digits.iter().map(|digit| char::from(b'0' + digit)).collect()
}

fn set(table_choice: char, digit: u8) -> &'static str {
    let table = if table_choice == 'A' { &SET_A } else { &SET_B };

    table[usize::from(digit)]
}

// ---- EAN-2 and EAN-5 ---------------------------------------------------------------------------

/// Parity of the five digits of an EAN-5, selected by the check value.
const EAN5_PARITY: [&str; 10] = [
    "BBAAA", "BABAA", "BAABA", "BAAAB", "ABBAA", "AABBA", "AAABB", "ABABA", "ABAAB", "AABAB",
];

pub(crate) fn ean_supplement(symbology: Symbology, data: &str) -> Result<Encoded> {
    let wanted = if symbology == Symbology::Ean2 { 2 } else { 5 };
    let digits = digits(symbology, data)?;

    if digits.len() != wanted {
        return Err(length(
            symbology,
            digits.len(),
            if wanted == 2 { "2 digits" } else { "5 digits" },
        ));
    }

    let parity: Vec<char> = if wanted == 2 {
        let value = usize::from(digits[0]) * 10 + usize::from(digits[1]);

        ["AA", "AB", "BA", "BB"][value % 4].chars().collect()
    } else {
        EAN5_PARITY[usize::from(ean5_check(&digits))].chars().collect()
    };

    // Start 1011, then the digits separated by 01.
    let mut modules: Vec<bool> = bits("1011").collect();

    for (index, digit) in digits.iter().enumerate() {
        if index > 0 {
            modules.extend(bits("01"));
        }

        modules.extend(bits(set(parity[index], *digit)));
    }

    Ok(Encoded::linear(modules, text_of(&digits)))
}

/// The value that selects the parity pattern of an EAN-5: `3 * (d1 + d3 + d5) + 9 * (d2 + d4)`
/// modulo 10.
pub(crate) fn ean5_check(digits: &[u8]) -> u8 {
    let odd = u32::from(digits[0]) + u32::from(digits[2]) + u32::from(digits[4]);
    let even = u32::from(digits[1]) + u32::from(digits[3]);

    u8::try_from((odd * 3 + even * 9) % 10).unwrap_or(0)
}

// ---- UPC-E -------------------------------------------------------------------------------------

/// Parity of the six digits for number system 0, selected by the check digit. Number system 1
/// uses the inverse.
const UPC_E_PARITY: [&str; 10] = [
    "BBBAAA", "BBABAA", "BBAABA", "BBAAAB", "BABBAA", "BAABBA", "BAAABB", "BABABA", "BABAAB", "BAABAB",
];

pub(crate) fn upc_e(data: &str) -> Result<Encoded> {
    let symbology = Symbology::UpcE;
    let digits = digits(symbology, data)?;

    // number system, the six digits and, when the input has it, the check digit.
    let (system, six, given_check) = match digits.len() {
        6 => (0, digits[..].to_vec(), None),
        7 => (digits[0], digits[1..].to_vec(), None),
        8 => (digits[0], digits[1..7].to_vec(), Some(digits[7])),
        11 | 12 => {
            let upc_a = &digits[..11];
            let compressed = compress(upc_a).ok_or_else(|| {
                Error::Encode(
                    "this UPC-A number cannot be written as UPC-E (the zeros are not where UPC-E needs them)".into(),
                )
            })?;
            let given = (digits.len() == 12).then(|| digits[11]);

            (upc_a[0], compressed, given)
        }
        count => {
            return Err(length(
                symbology,
                count,
                "6, 7 or 8 digits, or the 11 or 12 digits of a UPC-A",
            ));
        }
    };

    if system > 1 {
        return Err(Error::InvalidCharacter {
            symbology,
            character: char::from(b'0' + system),
            position: 0,
        });
    }

    let mut upc_a = vec![system];
    upc_a.extend(expand(&six));
    let check = gs1_check_digit(&upc_a);

    if let Some(actual) = given_check
        && actual != check
    {
        return Err(Error::Checksum {
            symbology,
            expected: check,
            actual,
        });
    }

    let parity = UPC_E_PARITY[usize::from(check)];
    let mut modules: Vec<bool> = bits("101").collect();

    for (index, digit) in six.iter().enumerate() {
        // Number system 1 flips every choice.
        let chosen = match (parity.as_bytes()[index], system) {
            (b'A', 0) | (b'B', 1) => 'A',
            _ => 'B',
        };

        modules.extend(bits(set(chosen, *digit)));
    }

    modules.extend(bits("010101"));

    let mut text = vec![system];
    text.extend(&six);
    text.push(check);

    Ok(Encoded::linear(modules, text_of(&text)))
}

/// The ten digits of a UPC-A (after the number system) that a UPC-E stands for.
fn expand(six: &[u8]) -> Vec<u8> {
    let [a, b, c, d, e, f] = [six[0], six[1], six[2], six[3], six[4], six[5]];

    match f {
        0..=2 => vec![a, b, f, 0, 0, 0, 0, c, d, e],
        3 => vec![a, b, c, 0, 0, 0, 0, 0, d, e],
        4 => vec![a, b, c, d, 0, 0, 0, 0, 0, e],
        _ => vec![a, b, c, d, e, 0, 0, 0, 0, f],
    }
}

/// The six digits of the UPC-E for the first 11 digits of a UPC-A, when its zeros allow it.
fn compress(upc_a: &[u8]) -> Option<Vec<u8>> {
    let manufacturer = &upc_a[1..6];
    let product = &upc_a[6..11];

    if matches!(manufacturer[2], 0..=2) && manufacturer[3..] == [0, 0] && product[..2] == [0, 0] {
        Some(vec![
            manufacturer[0],
            manufacturer[1],
            product[2],
            product[3],
            product[4],
            manufacturer[2],
        ])
    } else if manufacturer[3..] == [0, 0] && product[..3] == [0, 0, 0] {
        Some(vec![
            manufacturer[0],
            manufacturer[1],
            manufacturer[2],
            product[3],
            product[4],
            3,
        ])
    } else if manufacturer[4] == 0 && product[..4] == [0, 0, 0, 0] {
        Some(vec![
            manufacturer[0],
            manufacturer[1],
            manufacturer[2],
            manufacturer[3],
            product[4],
            4,
        ])
    } else if product[..4] == [0, 0, 0, 0] && product[4] >= 5 {
        Some(vec![
            manufacturer[0],
            manufacturer[1],
            manufacturer[2],
            manufacturer[3],
            manufacturer[4],
            product[4],
        ])
    } else {
        None
    }
}

// ---- MSI Plessey -------------------------------------------------------------------------------

pub(crate) fn msi(symbology: Symbology, data: &str) -> Result<Encoded> {
    let mut digits = digits(symbology, data)?;

    if digits.is_empty() {
        return Err(length(symbology, 0, "at least 1 digit"));
    }

    if symbology == Symbology::MsiChecksum {
        let check = msi_mod11_check(&digits);

        // A check value of 10 is written as the two digits 1 and 0.
        if check == 10 {
            digits.extend([1, 0]);
        } else {
            digits.push(check);
        }
    }

    // Start 110, every digit as four bits (1 is 110, 0 is 100), stop 1001.
    let mut modules: Vec<bool> = bits("110").collect();

    for digit in &digits {
        for shift in (0..4).rev() {
            modules.extend(bits(if (digit >> shift) & 1 == 1 { "110" } else { "100" }));
        }
    }

    modules.extend(bits("1001"));

    Ok(Encoded::linear(modules, text_of(&digits)))
}

/// The IBM modulo 11 check: weights 2 to 7 from the right, `(11 - sum % 11) % 11`.
pub(crate) fn msi_mod11_check(digits: &[u8]) -> u8 {
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| u32::from(*digit) * (2 + u32::try_from(index % 6).unwrap_or(0)))
        .sum();

    u8::try_from((11 - sum % 11) % 11).unwrap_or(0)
}

// ---- Code 11 -----------------------------------------------------------------------------------

/// Element widths (bar, space, bar, space, bar) of `0` to `9` and `-`, then the start and stop.
const CODE11: [[u8; 5]; 12] = [
    [1, 1, 1, 1, 2],
    [2, 1, 1, 1, 2],
    [1, 2, 1, 1, 2],
    [2, 2, 1, 1, 1],
    [1, 1, 2, 1, 2],
    [2, 1, 2, 1, 1],
    [1, 2, 2, 1, 1],
    [1, 1, 1, 2, 2],
    [2, 1, 1, 2, 1],
    [2, 1, 1, 1, 1],
    [1, 1, 2, 1, 1],
    [1, 1, 2, 2, 1],
];

pub(crate) fn code11(data: &str) -> Result<Encoded> {
    let symbology = Symbology::Code11;

    if data.is_empty() {
        return Err(length(symbology, 0, "at least 1 character"));
    }

    // Values: digits are themselves, '-' is 10.
    let mut values = Vec::with_capacity(data.len() + 2);

    for (position, character) in data.chars().enumerate() {
        match character {
            '0'..='9' => values.push(u8::try_from(u32::from(character) - u32::from('0')).unwrap_or(0)),
            '-' => values.push(10),
            _ => {
                return Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                });
            }
        }
    }

    let c = code11_check(&values, 10);
    values.push(c);

    // The K check only from 10 data characters.
    if data.chars().count() >= 10 {
        let k = code11_check(&values, 9);
        values.push(k);
    }

    let mut modules = Vec::new();
    let mut push = |widths_of: &[u8; 5], gap: bool| {
        modules.extend(widths(widths_of));

        if gap {
            modules.push(false);
        }
    };

    push(&CODE11[11], true);

    for value in &values {
        push(&CODE11[usize::from(*value)], true);
    }

    push(&CODE11[11], false);

    let text = values
        .iter()
        .map(|value| if *value == 10 { '-' } else { char::from(b'0' + value) })
        .collect();

    Ok(Encoded::linear(modules, text))
}

/// Code 11 check value: weights 1, 2, ... from the right, wrapping after `wrap`, modulo 11.
pub(crate) fn code11_check(values: &[u8], wrap: u32) -> u8 {
    let mut weight = 1;
    let mut sum = 0_u32;

    for value in values.iter().rev() {
        sum += weight * u32::from(*value);
        weight = if weight == wrap { 1 } else { weight + 1 };
    }

    u8::try_from(sum % 11).unwrap_or(0)
}

// ---- Pharmacode --------------------------------------------------------------------------------

pub(crate) fn pharmacode(data: &str) -> Result<Encoded> {
    let symbology = Symbology::Pharmacode;
    let value = pharma_value(symbology, data, 3, 131_070, "an integer from 3 to 131070")?;

    // Read right to left: even is a wide bar, odd a narrow one.
    let mut bars = Vec::new();
    let mut rest = value;

    while rest > 0 {
        if rest % 2 == 0 {
            bars.push(3_u8);
            rest = (rest - 2) / 2;
        } else {
            bars.push(1_u8);
            rest = (rest - 1) / 2;
        }
    }

    let mut modules = Vec::new();

    for (index, width) in bars.iter().rev().enumerate() {
        if index > 0 {
            modules.extend([false, false]);
        }

        modules.extend(std::iter::repeat_n(true, usize::from(*width)));
    }

    Ok(Encoded::linear(modules, value.to_string()))
}

pub(crate) fn pharma_value(
    symbology: Symbology,
    data: &str,
    min: u64,
    max: u64,
    expected: &'static str,
) -> Result<u64> {
    let digits = digits(symbology, data)?;

    if digits.is_empty() || digits.len() > 9 {
        return Err(length(symbology, digits.len(), expected));
    }

    let value = digits.iter().fold(0_u64, |value, digit| value * 10 + u64::from(*digit));

    if value < min || value > max {
        return Err(Error::Encode(format!(
            "{symbology} value {value} is out of range, expected {expected}"
        )));
    }

    Ok(value)
}
