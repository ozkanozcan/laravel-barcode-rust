//! GS1-128: Code 128 that starts with FNC1 and carries GS1 Application Identifiers. The input is
//! the usual human readable form, `(01)09501101530003(17)140704(10)AB-123`. Application
//! Identifiers with a fixed length follow each other directly, the others are closed with FNC1
//! unless they are last.

use barcoders::sym::code128::Code128;

use crate::encode::{Output, gs1_check_digit, library};
use crate::error::{Error, Result};
use crate::options::Symbology;

const FNC1: char = '\u{0179}';
const SET_B: char = '\u{0181}';
const SET_C: char = '\u{0106}';

/// One Application Identifier and its data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Element {
    pub(crate) ai: String,
    pub(crate) data: String,
}

/// The length of the data of the Application Identifiers that have a predefined length, in the
/// GS1 General Specifications (these never need an FNC1 after them).
fn fixed_length(ai: &str) -> Option<usize> {
    let two: u32 = ai.get(..2)?.parse().ok()?;
    let three: u32 = ai.get(..3).and_then(|prefix| prefix.parse().ok()).unwrap_or(0);

    match two {
        0 => Some(18),
        1 | 2 => Some(14),
        11..=13 | 15..=17 => Some(6),
        20 => Some(2),
        31..=36 if ai.len() == 4 => Some(6),
        _ if (410..=417).contains(&three) => Some(13),
        _ => None,
    }
}

/// Splits `(AI)data(AI)data` into elements.
pub(crate) fn parse(input: &str) -> Result<Vec<Element>> {
    let symbology = Symbology::Gs1128;
    let invalid = |position: usize, character: char| Error::InvalidCharacter {
        symbology,
        character,
        position,
    };
    let mut elements: Vec<Element> = Vec::new();
    let mut characters = input.chars().enumerate().peekable();

    while let Some((position, character)) = characters.next() {
        if character != '(' {
            return Err(invalid(position, character));
        }

        let mut ai = String::new();

        loop {
            match characters.next() {
                Some((_, ')')) => break,
                Some((_, digit)) if digit.is_ascii_digit() => ai.push(digit),
                Some((at, other)) => return Err(invalid(at, other)),
                None => {
                    return Err(Error::Encode(
                        "GS1-128 data has an Application Identifier without a closing parenthesis".into(),
                    ));
                }
            }
        }

        if !(2..=4).contains(&ai.len()) {
            return Err(Error::Encode(format!(
                "[{ai}] is not an Application Identifier, they have 2 to 4 digits"
            )));
        }

        let mut data = String::new();

        while let Some((at, next)) = characters.peek().copied() {
            if next == '(' {
                break;
            }

            if !(' '..='~').contains(&next) || next == ')' {
                return Err(invalid(at, next));
            }

            data.push(next);
            characters.next();
        }

        if data.is_empty() {
            return Err(Error::Encode(format!(
                "GS1-128 Application Identifier ({ai}) has no data"
            )));
        }

        elements.push(Element { ai, data });
    }

    if elements.is_empty() {
        return Err(Error::InvalidLength {
            symbology,
            length: 0,
            expected: "at least one (AI)data pair",
        });
    }

    Ok(elements)
}

/// Checks lengths, digits and check digits of the elements this crate knows the rules of.
fn validate(element: &Element) -> Result<()> {
    let symbology = Symbology::Gs1128;
    let numeric = fixed_length(&element.ai).is_some();

    if numeric {
        for (position, character) in element.data.chars().enumerate() {
            if !character.is_ascii_digit() {
                return Err(Error::InvalidCharacter {
                    symbology,
                    character,
                    position,
                });
            }
        }
    }

    if let Some(expected) = fixed_length(&element.ai)
        && element.data.len() != expected
    {
        return Err(Error::Encode(format!(
            "GS1-128 ({}) needs {expected} digits, got {}",
            element.ai,
            element.data.len()
        )));
    }

    // GTIN, SSCC, contained GTIN and the "ship to" style location numbers end in a check digit.
    if matches!(
        element.ai.as_str(),
        "00" | "01" | "02" | "410" | "411" | "412" | "413" | "414" | "415" | "416" | "417"
    ) {
        let digits: Vec<u8> = element.data.bytes().map(|byte| byte - b'0').collect();
        let (body, last) = digits.split_at(digits.len() - 1);
        let expected = gs1_check_digit(body);

        if expected != last[0] {
            return Err(Error::Checksum {
                symbology,
                expected,
                actual: last[0],
            });
        }
    }

    // Dates are YYMMDD, the day 00 means "no day".
    if matches!(element.ai.as_str(), "11" | "12" | "13" | "15" | "16" | "17") {
        let month: u32 = element.data[2..4].parse().unwrap_or(0);
        let day: u32 = element.data[4..6].parse().unwrap_or(0);

        if !(1..=12).contains(&month) || day > 31 {
            return Err(Error::Encode(format!(
                "GS1-128 ({}) {} is not a YYMMDD date",
                element.ai, element.data
            )));
        }
    }

    Ok(())
}

/// The Code 128 symbol characters (this crate's `barcoders` notation) for the elements: FNC1
/// first, FNC1 after every element that has no predefined length, digit runs in set C.
pub(crate) fn symbol_string(elements: &[Element]) -> String {
    #[derive(Clone, Copy)]
    enum Token {
        Fnc1,
        Char(char),
    }

    let mut tokens = vec![Token::Fnc1];

    for (index, element) in elements.iter().enumerate() {
        tokens.extend(element.ai.chars().map(Token::Char));
        tokens.extend(element.data.chars().map(Token::Char));

        if fixed_length(&element.ai).is_none() && index + 1 < elements.len() {
            tokens.push(Token::Fnc1);
        }
    }

    let digit_run = |from: usize| {
        tokens[from..]
            .iter()
            .take_while(|token| matches!(token, Token::Char(c) if c.is_ascii_digit()))
            .count()
    };

    let mut out = String::new();
    let mut index = 0;

    // The symbol starts in set C when digits follow, otherwise in set B; FNC1 exists in both.
    let mut in_c = digit_run(1) >= 4;

    out.push(if in_c { SET_C } else { SET_B });

    while index < tokens.len() {
        match tokens[index] {
            Token::Fnc1 => {
                out.push(FNC1);
                index += 1;
            }
            Token::Char(character) => {
                let run = digit_run(index);

                if in_c && run >= 2 {
                    let take = run - run % 2;

                    out.extend(tokens[index..index + take].iter().filter_map(|token| match token {
                        Token::Char(c) => Some(*c),
                        Token::Fnc1 => None,
                    }));
                    index += take;
                } else if !in_c && run >= 4 && run % 2 == 1 {
                    // An odd run gives its first digit to set B and the rest to set C.
                    out.push(character);
                    index += 1;
                } else if !in_c && run >= 4 {
                    out.push(SET_C);
                    in_c = true;
                } else {
                    if in_c {
                        out.push(SET_B);
                        in_c = false;
                    }

                    out.push(character);
                    index += 1;
                }
            }
        }
    }

    out
}

pub(crate) fn encode(data: &str) -> Result<Output> {
    let elements = parse(data)?;

    for element in &elements {
        validate(element)?;
    }

    let pattern = Code128::new(symbol_string(&elements)).map_err(library)?.encode();
    let text = elements
        .iter()
        .map(|element| format!("({}){}", element.ai, element.data))
        .collect();

    Ok((pattern, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbols(input: &str) -> String {
        symbol_string(&parse(input).unwrap())
    }

    #[test]
    fn digits_use_set_c_and_text_uses_set_b() {
        assert_eq!(
            symbols("(01)09501101530003(17)140704(10)AB-123"),
            "\u{106}\u{179}01095011015300031714070410\u{181}AB-123"
        );
    }

    #[test]
    fn variable_length_elements_are_closed_with_fnc1() {
        assert_eq!(
            symbols("(10)ABC(21)123456"),
            "\u{181}\u{179}10ABC\u{179}\u{106}21123456"
        );
        // A fixed length element needs no separator.
        assert_eq!(symbols("(17)140704(10)7"), "\u{106}\u{179}1714070410\u{181}7");
    }

    #[test]
    fn odd_digit_runs_hand_the_first_digit_to_set_b() {
        assert_eq!(symbols("(10)A(21)12345"), "\u{181}\u{179}10A\u{179}2\u{106}112345");
    }

    #[test]
    fn invalid_input_is_a_typed_error() {
        assert!(matches!(
            encode("0109501101530003"),
            Err(Error::InvalidCharacter { .. })
        ));
        assert!(matches!(
            encode("(01)09501101530004"),
            Err(Error::Checksum {
                expected: 3,
                actual: 4,
                ..
            })
        ));
        assert!(encode("(01)0950110153000").is_err(), "length");
        assert!(encode("(17)141304").is_err(), "month 13");
        assert!(encode("(1)12").is_err());
        assert!(encode("(10)").is_err());
        assert!(encode("").is_err());
    }
}
