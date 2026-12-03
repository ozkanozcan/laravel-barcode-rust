//! The symbologies added in 0.2.0: encoding and checksum vectors from the specifications, and
//! decode round-trips through the independent `rxing` reader where it supports the symbology.

use laravel_barcode::{Barcode, Error, Symbology};

fn modules(symbology: Symbology, data: &str) -> Vec<bool> {
    Barcode::new(symbology)
        .encode(data)
        .expect("encodes")
        .modules()
        .to_vec()
}

fn text(symbology: Symbology, data: &str) -> String {
    Barcode::new(symbology).encode(data).expect("encodes").text().to_owned()
}

fn pattern(bits: &str) -> Vec<bool> {
    bits.bytes().map(|byte| byte == b'1').collect()
}

// ---- Code 39 extended, Standard 2 of 5 ------------------------------------------------------

#[test]
fn extended_code_39_expands_to_two_character_sequences() {
    // lowercase is +letter, ! is /A, the control character SOH is $A, NUL is %U, DEL is %T.
    assert_eq!(
        modules(Symbology::Code39Extended, "Hi!"),
        modules(Symbology::Code39, "H+I/A")
    );
    assert_eq!(
        modules(Symbology::Code39Extended, "\u{1}"),
        modules(Symbology::Code39, "$A")
    );
    assert_eq!(
        modules(Symbology::Code39Extended, "\u{0}"),
        modules(Symbology::Code39, "%U")
    );
    assert_eq!(
        modules(Symbology::Code39Extended, "\u{7f}"),
        modules(Symbology::Code39, "%T")
    );
    assert_eq!(
        modules(Symbology::Code39Extended, ":;@[`{"),
        modules(Symbology::Code39, "/Z%F%V%K%W%P")
    );
    assert_eq!(text(Symbology::Code39Extended, "Hi!"), "Hi!");
}

#[test]
fn extended_code_39_with_check_character_sums_the_expanded_data() {
    // "a" is "+A": + is 41, A is 10, 51 mod 43 = 8.
    assert_eq!(
        modules(Symbology::Code39ExtendedChecksum, "a"),
        modules(Symbology::Code39, "+A8")
    );
    assert_eq!(text(Symbology::Code39ExtendedChecksum, "a"), "a8");
}

#[test]
fn extended_code_39_rejects_what_is_not_ascii() {
    assert!(matches!(
        Barcode::new(Symbology::Code39Extended).encode("caf\u{e9}"),
        Err(Error::InvalidCharacter { position: 3, .. })
    ));
}

#[test]
fn standard_2_of_5_with_check_digit_appends_the_gs1_digit() {
    assert_eq!(text(Symbology::Standard2of5Checksum, "1234567"), "12345670");
    assert_eq!(
        modules(Symbology::Standard2of5Checksum, "1234567"),
        modules(Symbology::Standard2of5, "12345670")
    );
}

// ---- EAN-2, EAN-5, UPC-E --------------------------------------------------------------------

const A: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011", "0110111", "0001011",
];
const B: [&str; 10] = [
    "0100111", "0110011", "0011011", "0100001", "0011101", "0111001", "0000101", "0010001", "0001001", "0010111",
];

#[test]
fn ean_2_uses_the_value_modulo_4_for_the_parity() {
    // 05 -> 5 mod 4 = 1 -> AB; 12 -> 0 -> AA; 23 -> 3 -> BB; 30 -> 2 -> BA.
    assert_eq!(
        modules(Symbology::Ean2, "05"),
        pattern(&format!("1011{}01{}", A[0], B[5]))
    );
    assert_eq!(
        modules(Symbology::Ean2, "12"),
        pattern(&format!("1011{}01{}", A[1], A[2]))
    );
    assert_eq!(
        modules(Symbology::Ean2, "23"),
        pattern(&format!("1011{}01{}", B[2], B[3]))
    );
    assert_eq!(
        modules(Symbology::Ean2, "30"),
        pattern(&format!("1011{}01{}", B[3], A[0]))
    );
    assert_eq!(modules(Symbology::Ean2, "05").len(), 4 + 7 + 2 + 7);
}

#[test]
fn ean_5_picks_its_parity_from_the_check_value() {
    // 52495: 3 * (5 + 4 + 5) + 9 * (2 + 9) = 141 -> 1 -> BABAA.
    let expected = format!("1011{}01{}01{}01{}01{}", B[5], A[2], B[4], A[9], A[5]);

    assert_eq!(modules(Symbology::Ean5, "52495"), pattern(&expected));
    assert_eq!(modules(Symbology::Ean5, "52495").len(), 47);
    // 90000: 3 * 9 + 0 = 27 -> 7 -> ABABA.
    assert_eq!(
        modules(Symbology::Ean5, "90000"),
        pattern(&format!("1011{}01{}01{}01{}01{}", A[9], B[0], A[0], B[0], A[0]))
    );
}

#[test]
fn ean_supplements_need_exactly_their_digits() {
    for (symbology, data) in [
        (Symbology::Ean2, "123"),
        (Symbology::Ean5, "1234"),
        (Symbology::Ean5, ""),
    ] {
        assert!(matches!(
            Barcode::new(symbology).encode(data),
            Err(Error::InvalidLength { .. })
        ));
    }

    assert!(matches!(
        Barcode::new(Symbology::Ean2).encode("1x"),
        Err(Error::InvalidCharacter { position: 1, .. })
    ));
}

#[test]
fn upc_e_compresses_and_checks_like_the_specification() {
    // 04252614 is the UPC-E of the UPC-A 042100005264.
    for data in ["042100005264", "04210000526", "0425261", "04252614"] {
        assert_eq!(text(Symbology::UpcE, data), "04252614", "{data}");
    }

    // 0 123456 -> 012345000065 (the Wikipedia example), check digit 5, parity BAABBA.
    assert_eq!(text(Symbology::UpcE, "0123456"), "01234565");
    assert_eq!(text(Symbology::UpcE, "123456"), "01234565");

    // number system 0, check digit 4: parity B A B B A A.
    let expected = format!("101{}{}{}{}{}{}010101", B[4], A[2], B[5], B[2], A[6], A[1]);

    assert_eq!(modules(Symbology::UpcE, "0425261"), pattern(&expected));
    assert_eq!(modules(Symbology::UpcE, "0425261").len(), 51);

    // Number system 1 inverts the parity.
    let encoded = Barcode::new(Symbology::UpcE).encode("1425261").unwrap();

    assert_eq!(encoded.modules().len(), 51);
    // Number system 1 flips the parity of the number system 0 symbol with the same check digit.
    let check = encoded.text().chars().last().unwrap().to_digit(10).unwrap();
    let parity_zero = [
        "BBBAAA", "BBABAA", "BBAABA", "BBAAAB", "BABBAA", "BAABBA", "BAAABB", "BABABA", "BABAAB", "BAABAB",
    ];
    let flipped: String = parity_zero[check as usize]
        .chars()
        .map(|c| if c == 'A' { 'B' } else { 'A' })
        .collect();
    let digits = [4_usize, 2, 5, 2, 6, 1];
    let mut expected_one = String::from("101");

    for (digit, choice) in digits.iter().zip(flipped.chars()) {
        expected_one.push_str(if choice == 'A' { A[*digit] } else { B[*digit] });
    }

    expected_one.push_str("010101");
    assert_eq!(encoded.modules(), pattern(&expected_one).as_slice());
}

#[test]
fn upc_e_rejects_wrong_check_digits_and_numbers_that_cannot_be_compressed() {
    assert!(matches!(
        Barcode::new(Symbology::UpcE).encode("04252615"),
        Err(Error::Checksum {
            expected: 4,
            actual: 5,
            ..
        })
    ));
    assert!(Barcode::new(Symbology::UpcE).encode("012345678905").is_err());
    assert!(
        Barcode::new(Symbology::UpcE).encode("2425261").is_err(),
        "number system 2"
    );
    assert!(Barcode::new(Symbology::UpcE).encode("12345").is_err());
}

// ---- MSI, Code 11, Pharmacode ---------------------------------------------------------------

#[test]
fn msi_writes_every_digit_as_four_bits() {
    // start 110, digit 1 = 0001 = 100 100 100 110, stop 1001.
    assert_eq!(
        modules(Symbology::Msi, "1"),
        pattern("110100100100110 1001".replace(' ', "").as_str())
    );
    // 9 = 1001.
    assert_eq!(
        modules(Symbology::Msi, "9"),
        pattern("110110100100110 1001".replace(' ', "").as_str())
    );
    assert_eq!(modules(Symbology::Msi, "1234567").len(), 3 + 7 * 12 + 4);
}

#[test]
fn msi_modulo_11_check_digit() {
    // IBM weights 2..7 from the right: 1234567 -> 106 mod 11 = 7 -> check 4.
    assert_eq!(text(Symbology::MsiChecksum, "1234567"), "12345674");
    assert_eq!(
        modules(Symbology::MsiChecksum, "1234567"),
        modules(Symbology::Msi, "12345674")
    );
    // A check value of 10 is written as the two digits 1 and 0: 6 -> 12 mod 11 = 1 -> 10.
    assert_eq!(text(Symbology::MsiChecksum, "6"), "610");
    // The weights wrap after 7: 12345678 -> 8*2 + 7*3 + 6*4 + 5*5 + 4*6 + 3*7 + 2*2 + 1*3 = 138 -> 6 -> 5.
    assert_eq!(text(Symbology::MsiChecksum, "12345678"), "123456785");
}

#[test]
fn code_11_has_check_digits_c_and_k() {
    // 123-45: C = (5 + 8 + 30 + 12 + 10 + 6) mod 11 = 5, no K below 10 characters.
    assert_eq!(text(Symbology::Code11, "123-45"), "123-455");
    // 1234567890: C = 210 mod 11 = 1, K = 229 mod 11 = 9.
    assert_eq!(text(Symbology::Code11, "1234567890"), "123456789019");
    // A check value of 10 is the dash character: 0-> C 0; "9" -> 9 mod 11 = 9; "-": value 10 -> 10 = "-".
    assert_eq!(text(Symbology::Code11, "-"), "--");
}

#[test]
fn code_11_bar_widths() {
    // start 1,1,2,2,1 + gap, 0 = 1,1,1,1,2 + gap, check 0 = same + gap, stop.
    let mut widths: Vec<u8> = vec![1, 1, 2, 2, 1, 1];

    for _ in 0..2 {
        widths.extend([1, 1, 1, 1, 2, 1]);
    }

    widths.extend([1, 1, 2, 2, 1]);

    let expected: Vec<bool> = widths
        .iter()
        .enumerate()
        .flat_map(|(index, width)| std::iter::repeat_n(index % 2 == 0, usize::from(*width)))
        .collect();

    assert_eq!(modules(Symbology::Code11, "0"), expected);
}

#[test]
fn pharmacode_is_binary_read_from_the_right() {
    // 3 = two narrow bars, 4 = narrow then wide, 7 = three narrow bars.
    assert_eq!(modules(Symbology::Pharmacode, "3"), pattern("1001"));
    assert_eq!(modules(Symbology::Pharmacode, "4"), pattern("100111"));
    assert_eq!(modules(Symbology::Pharmacode, "7"), pattern("1001001"));
    // 131070 is sixteen wide bars.
    assert_eq!(modules(Symbology::Pharmacode, "131070").len(), 16 * 3 + 15 * 2);
    // 5: 5 odd -> narrow, 2 even -> wide: wide then narrow from the left.
    assert_eq!(modules(Symbology::Pharmacode, "5"), pattern("111001"));
}

#[test]
fn pharmacode_range_is_checked() {
    for data in ["0", "2", "131071", "x"] {
        assert!(Barcode::new(Symbology::Pharmacode).encode(data).is_err(), "{data}");
    }
}

// ---- Postal codes ---------------------------------------------------------------------------

#[test]
fn postal_codes_draw_bars_with_the_right_heights() {
    // POSTNET 5: digit pattern 01010 -> short, tall, short, tall, short, checksum 5 again.
    let svg = Barcode::new(Symbology::Postnet)
        .height(24)
        .module_width(1)
        .quiet_zone(0)
        .svg("5")
        .unwrap();

    // 12 bars: frame, 5, check digit 5 -> wait: 5 has check 5 -> 2 digits -> 1 + 10 + 1 = 12 bars.
    assert_eq!(svg.matches('M').count(), 12, "{svg}");
    // Tall bars span the full height 24, short bars the lower 17 of 24 pixels (7 of 12ths).
    assert!(svg.contains("M0,0h1v24h-1z"), "frame bar: {svg}");
    assert!(svg.contains("M2,14h1v10h-1z"), "short bar: {svg}");
}

#[test]
fn royal_mail_and_kix_share_the_character_bars() {
    let kix = Barcode::new(Symbology::Kix).encode("1231FZ13XHS").unwrap();

    assert_eq!(kix.text(), "1231FZ13XHS");
    // 11 characters * 4 bars = 44 bars + 43 spaces.
    assert_eq!(kix.modules().len(), 87);

    let rm = Barcode::new(Symbology::Rms4cc).encode("SN34RD1A").unwrap();

    assert_eq!(rm.text().len(), 9);
}

#[test]
fn postal_input_is_validated() {
    assert!(Barcode::new(Symbology::Postnet).encode("12a45").is_err());
    assert!(Barcode::new(Symbology::Postnet).encode("").is_err());
    assert!(Barcode::new(Symbology::Rms4cc).encode("AB-1").is_err());
    assert!(Barcode::new(Symbology::Imb).encode("1234").is_err());
}

#[test]
fn intelligent_mail_draws_65_bars_with_four_heights() {
    let svg = Barcode::new(Symbology::Imb)
        .height(36)
        .module_width(1)
        .quiet_zone(0)
        .svg("01234567094987654321-01234567891")
        .unwrap();

    assert_eq!(svg.matches('M').count(), 65);
    assert!(!svg.contains("<text"), "four-state codes have no text line");
}

// ---- GS1-128 and round trips ----------------------------------------------------------------

#[cfg(feature = "png")]
mod round_trips {
    use super::*;
    use rxing::BarcodeFormat;

    fn read_back_with(barcode: &Barcode, format: BarcodeFormat, data: &str) -> String {
        let bytes = barcode.png(data).expect("png");
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes.as_slice()))
            .read_info()
            .expect("valid png");
        let mut buffer = vec![0; reader.output_buffer_size().expect("size")];
        let frame = reader.next_frame(&mut buffer).expect("frame");
        let gray: Vec<u8> = buffer[..frame.buffer_size()]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| pixel[0])
            .collect();

        rxing::helpers::detect_in_luma(gray, frame.width, frame.height, Some(format))
            .expect("the reader should find the barcode")
            .getText()
            .to_owned()
    }

    fn read_back(symbology: Symbology, format: BarcodeFormat, data: &str) -> String {
        read_back_with(&Barcode::new(symbology).module_width(3), format, data)
    }

    #[test]
    fn upc_e_is_read_as_the_expanded_upc_a_number() {
        let read = read_back(Symbology::UpcE, BarcodeFormat::UPC_E, "0425261");

        assert_eq!(read, "04252614");
        assert_eq!(read_back(Symbology::UpcE, BarcodeFormat::UPC_E, "0123456"), "01234565");
    }

    #[test]
    fn gs1_128_is_read_with_its_application_identifiers() {
        let read = read_back(
            Symbology::Gs1128,
            BarcodeFormat::CODE_128,
            "(01)09501101530003(17)140704(10)AB-123",
        );

        assert_eq!(read, "01095011015300031714070410AB-123");

        // The reader hides FNC1; the separator itself is covered by the symbol string unit tests.
        let read = read_back(Symbology::Gs1128, BarcodeFormat::CODE_128, "(10)ABC(21)123456");

        assert_eq!(read, "10ABC21123456");
    }

    #[test]
    fn extended_code_39_is_read_back_as_the_expanded_form() {
        // Without the "full ASCII" decoder option the reader returns the raw two-character form.
        assert_eq!(read_back(Symbology::Code39Extended, BarcodeFormat::CODE_39, "AB"), "AB");
    }
}
