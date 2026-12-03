//! Core behaviour: validation, typed errors, SVG structure, PNG output and decode round-trips with
//! the independent `rxing` reader.

use laravel_barcode::{Barcode, Color, Error, Symbology};
#[cfg(feature = "png")]
use rxing::BarcodeFormat;

#[cfg(feature = "png")]
fn decode_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("valid png");
    let mut buffer = vec![0; reader.output_buffer_size().expect("size")];
    let frame = reader.next_frame(&mut buffer).expect("frame");
    let gray = buffer[..frame.buffer_size()]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|pixel| pixel[0])
        .collect();

    (frame.width, frame.height, gray)
}

#[cfg(feature = "png")]
fn read_back(symbology: Symbology, format: BarcodeFormat, data: &str) -> String {
    let bytes = Barcode::new(symbology).module_width(3).png(data).expect("png");
    let (width, height, gray) = decode_png(&bytes);

    rxing::helpers::detect_in_luma(gray, width, height, Some(format))
        .expect("the reader should find the barcode")
        .getText()
        .to_owned()
}

#[cfg(feature = "png")]
mod round_trips {
    use super::*;

    #[test]
    fn code128_automatic_sets() {
        for data in [
            "Hello, World!",
            "ABC123456XY",
            "1234567890",
            "123456789",
            "a",
            "lowercase and UPPER 09",
            "SKU-0042/7",
            "~{|}",
        ] {
            assert_eq!(
                read_back(Symbology::Code128, BarcodeFormat::CODE_128, data),
                data,
                "{data}"
            );
        }
    }

    #[test]
    fn code128_forced_sets() {
        assert_eq!(
            read_back(Symbology::Code128A, BarcodeFormat::CODE_128, "ABC 123"),
            "ABC 123"
        );
        assert_eq!(
            read_back(Symbology::Code128B, BarcodeFormat::CODE_128, "abc xyz"),
            "abc xyz"
        );
        assert_eq!(
            read_back(Symbology::Code128C, BarcodeFormat::CODE_128, "00123456"),
            "00123456"
        );
    }

    #[test]
    fn code39_and_checksum_variant() {
        assert_eq!(
            read_back(Symbology::Code39, BarcodeFormat::CODE_39, "HELLO-123"),
            "HELLO-123"
        );
        assert_eq!(read_back(Symbology::Code39, BarcodeFormat::CODE_39, "lower"), "LOWER");
        // CODE39 with modulo 43: C(12) O(24) D(13) E(14) = 63 mod 43 = 20 -> K.
        assert_eq!(
            read_back(Symbology::Code39Checksum, BarcodeFormat::CODE_39, "CODE"),
            "CODEK"
        );
    }

    #[test]
    fn code93() {
        assert_eq!(read_back(Symbology::Code93, BarcodeFormat::CODE_93, "TEST93"), "TEST93");
    }

    #[test]
    fn ean13_with_and_without_check_digit() {
        assert_eq!(
            read_back(Symbology::Ean13, BarcodeFormat::EAN_13, "4006381333931"),
            "4006381333931"
        );
        assert_eq!(
            read_back(Symbology::Ean13, BarcodeFormat::EAN_13, "400638133393"),
            "4006381333931"
        );
    }

    #[test]
    fn ean8() {
        assert_eq!(read_back(Symbology::Ean8, BarcodeFormat::EAN_8, "96385074"), "96385074");
        assert_eq!(read_back(Symbology::Ean8, BarcodeFormat::EAN_8, "9638507"), "96385074");
    }

    #[test]
    fn upca() {
        assert_eq!(
            read_back(Symbology::UpcA, BarcodeFormat::UPC_A, "036000291452"),
            "036000291452"
        );
        assert_eq!(
            read_back(Symbology::UpcA, BarcodeFormat::UPC_A, "03600029145"),
            "036000291452"
        );
    }

    #[test]
    fn itf_with_and_without_check_digit() {
        assert_eq!(read_back(Symbology::Itf, BarcodeFormat::ITF, "12345670"), "12345670");
        // The GS1 check digit of 1234567 is 0.
        assert_eq!(
            read_back(Symbology::ItfChecksum, BarcodeFormat::ITF, "1234567"),
            "12345670"
        );
    }

    #[test]
    fn codabar_with_and_without_guards() {
        assert_eq!(
            read_back(Symbology::Codabar, BarcodeFormat::CODABAR, "A40156B"),
            "40156"
        );
        assert_eq!(
            read_back(Symbology::Codabar, BarcodeFormat::CODABAR, "1234-5"),
            "1234-5"
        );
    }
}

#[test]
fn check_digits_are_computed_and_shown_in_the_text() {
    let encoded = Barcode::new(Symbology::Ean13).encode("400638133393").unwrap();

    assert_eq!(encoded.text(), "4006381333931");
    assert_eq!(encoded.modules().len(), 95, "EAN-13 is 95 modules wide");
    assert_eq!(
        Barcode::new(Symbology::UpcA)
            .encode("03600029145")
            .unwrap()
            .modules()
            .len(),
        95
    );
    assert_eq!(
        Barcode::new(Symbology::Ean8).encode("9638507").unwrap().modules().len(),
        67
    );
}

#[test]
fn wrong_check_digits_are_typed_errors() {
    for (symbology, data, expected, actual) in [
        (Symbology::Ean13, "4006381333932", 1, 2),
        (Symbology::Ean8, "96385075", 4, 5),
        (Symbology::UpcA, "036000291453", 2, 3),
    ] {
        let error = Barcode::new(symbology).svg(data).unwrap_err();

        assert!(
            matches!(&error, Error::Checksum { symbology: s, expected: e, actual: a } if *s == symbology && *e == expected && *a == actual),
            "{symbology}: {error}"
        );
    }
}

#[test]
fn invalid_characters_report_their_position() {
    let error = Barcode::new(Symbology::Ean13).svg("40063813339x1").unwrap_err();

    assert!(matches!(
        error,
        Error::InvalidCharacter {
            symbology: Symbology::Ean13,
            character: 'x',
            position: 11,
        }
    ));
    assert!(matches!(
        Barcode::new(Symbology::Code39).svg("AB#"),
        Err(Error::InvalidCharacter {
            character: '#',
            position: 2,
            ..
        })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Code128).svg("caf\u{e9}"),
        Err(Error::InvalidCharacter {
            character: '\u{e9}',
            position: 3,
            ..
        })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Code128A).svg("abc"),
        Err(Error::InvalidCharacter {
            character: 'a',
            position: 0,
            ..
        })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Codabar).svg("12E4"),
        Err(Error::InvalidCharacter {
            character: 'E',
            position: 2,
            ..
        })
    ));
}

#[test]
fn invalid_lengths_are_typed_errors() {
    assert!(matches!(
        Barcode::new(Symbology::Ean13).svg("123"),
        Err(Error::InvalidLength { length: 3, .. })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Code128).svg(""),
        Err(Error::InvalidLength { length: 0, .. })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Itf).svg("123"),
        Err(Error::InvalidLength { .. })
    ));
    assert!(matches!(
        Barcode::new(Symbology::ItfChecksum).svg("1234"),
        Err(Error::InvalidLength { .. })
    ));
    assert!(matches!(
        Barcode::new(Symbology::Code128C).svg("123"),
        Err(Error::InvalidLength { .. })
    ));
}

#[test]
fn control_characters_encode_in_set_a_and_are_left_out_of_the_text() {
    let encoded = Barcode::new(Symbology::Code128).encode("AB\tC").unwrap();

    assert_eq!(encoded.text(), "ABC");
    assert!(!encoded.modules().is_empty());
}

#[test]
fn svg_has_the_expected_structure() {
    let svg = Barcode::new(Symbology::Ean13)
        .module_width(2)
        .height(80)
        .quiet_zone(5)
        .foreground(Color::from_hex("#1d4ed8").unwrap())
        .svg("4006381333931")
        .unwrap();

    // 95 modules + 2 x 5 quiet zone = 105 modules, 2 px each; 80 px of bars + 16 px of text.
    assert!(svg.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg "));
    assert!(
        svg.contains("width=\"210\" height=\"96\" viewBox=\"0 0 210 96\""),
        "{svg}"
    );
    assert!(svg.contains("<rect width=\"210\" height=\"96\" fill=\"#ffffff\"/>"));
    assert!(svg.contains("<path fill=\"#1d4ed8\" d=\"M10,0h2v80h-2z"));
    assert!(svg.contains(">4006381333931</text>"));
    assert!(svg.trim_end().ends_with("</svg>"));
}

#[test]
fn text_can_be_hidden_and_is_escaped() {
    let without = Barcode::new(Symbology::Code128).show_text(false).svg("abc").unwrap();
    let with = Barcode::new(Symbology::Code128).svg("a&b<c>\"").unwrap();

    assert!(!without.contains("<text"));
    assert!(with.contains(">a&amp;b&lt;c&gt;&quot;</text>"));
}

#[test]
fn transparent_background_and_inline_svg() {
    let svg = Barcode::new(Symbology::Code39)
        .background(Color::TRANSPARENT)
        .svg_inline("X")
        .unwrap();

    assert!(!svg.contains("<rect"));
    assert!(svg.starts_with("<svg "));
}

#[test]
fn an_unreasonably_large_image_is_rejected() {
    let error = Barcode::new(Symbology::Code128)
        .module_width(100_000)
        .height(100_000)
        .svg("abc")
        .unwrap_err();

    assert!(matches!(error, Error::TooLarge { .. }));
}

#[test]
fn symbologies_parse_from_milon_names_and_aliases() {
    for (name, symbology) in [
        ("C128", Symbology::Code128),
        ("c128a", Symbology::Code128A),
        ("code-128", Symbology::Code128),
        ("C39+", Symbology::Code39Checksum),
        ("EAN13", Symbology::Ean13),
        ("upc-a", Symbology::UpcA),
        ("I25", Symbology::Itf),
        ("I25+", Symbology::ItfChecksum),
        ("S25", Symbology::Standard2of5),
        ("CODABAR", Symbology::Codabar),
    ] {
        assert_eq!(name.parse::<Symbology>().unwrap(), symbology, "{name}");
        assert_eq!(symbology.as_str().parse::<Symbology>().unwrap(), symbology);
    }

    assert!(matches!(
        "nope".parse::<Symbology>(),
        Err(Error::InvalidOption {
            option: "barcode type",
            ..
        })
    ));
    assert!(matches!("nope".parse::<Color>(), Err(Error::InvalidColor(_))));
}

#[test]
fn standard_2of5_encodes_digits() {
    let encoded = Barcode::new(Symbology::Standard2of5).encode("12345").unwrap();

    assert!(!encoded.modules().is_empty());
    assert_eq!(encoded.text(), "12345");
}

#[test]
fn svg_data_uri_has_the_right_prefix() {
    assert!(
        Barcode::new(Symbology::Code128)
            .svg_data_uri("x")
            .unwrap()
            .starts_with("data:image/svg+xml;base64,PD94bWwg")
    );
}

#[cfg(feature = "png")]
mod png_output {
    use super::*;

    #[test]
    fn png_has_a_valid_header_and_the_expected_size() {
        let bytes = Barcode::new(Symbology::Ean13)
            .module_width(2)
            .height(50)
            .quiet_zone(10)
            .png("4006381333931")
            .unwrap();
        let (width, height, _) = decode_png(&bytes);

        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!((width, height), ((95 + 20) * 2, 50));
    }

    #[test]
    fn colors_end_up_in_the_pixels() {
        let bytes = Barcode::new(Symbology::Code39)
            .foreground(Color::rgb(255, 0, 0))
            .background(Color::TRANSPARENT)
            .png("A")
            .unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(&bytes[..])).read_info().unwrap();
        let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut buffer).unwrap();

        assert_eq!(&buffer[..4], &[255, 255, 255, 0]);
        assert!(buffer.as_chunks::<4>().0.contains(&[255, 0, 0, 255]));
    }

    #[test]
    fn png_data_uris_have_the_right_prefix() {
        assert!(
            Barcode::new(Symbology::Code128)
                .png_data_uri("x")
                .unwrap()
                .starts_with("data:image/png;base64,iVBORw0KGgo")
        );
    }
}

#[test]
fn symbology_all_lists_every_variant_once_and_round_trips() {
    // The exhaustive match fails to compile when a variant is added without updating this test.
    fn position(symbology: Symbology) -> usize {
        match symbology {
            Symbology::Code128 => 0,
            Symbology::Code128A => 1,
            Symbology::Code128B => 2,
            Symbology::Code128C => 3,
            Symbology::Code39 => 4,
            Symbology::Code39Checksum => 5,
            Symbology::Code93 => 6,
            Symbology::Ean13 => 7,
            Symbology::Ean8 => 8,
            Symbology::UpcA => 9,
            Symbology::Itf => 10,
            Symbology::ItfChecksum => 11,
            Symbology::Standard2of5 => 12,
            Symbology::Codabar => 13,
            Symbology::Standard2of5Checksum => 14,
            Symbology::Code39Extended => 15,
            Symbology::Code39ExtendedChecksum => 16,
            Symbology::Ean2 => 17,
            Symbology::Ean5 => 18,
            Symbology::UpcE => 19,
            Symbology::Msi => 20,
            Symbology::MsiChecksum => 21,
            Symbology::Code11 => 22,
            Symbology::Pharmacode => 23,
            Symbology::Pharmacode2Track => 24,
            Symbology::Postnet => 25,
            Symbology::Planet => 26,
            Symbology::Rms4cc => 27,
            Symbology::Kix => 28,
            Symbology::Imb => 29,
            Symbology::Gs1128 => 30,
            Symbology::QrCode => 31,
            Symbology::Pdf417 => 32,
            Symbology::DataMatrix => 33,
        }
    }

    assert_eq!(Symbology::ALL.len(), 34);
    for (index, symbology) in Symbology::ALL.iter().enumerate() {
        assert_eq!(position(*symbology), index);
        assert_eq!(symbology.as_str().parse::<Symbology>().unwrap(), *symbology);
    }
}
