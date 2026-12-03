//! Two-dimensional codes and the HTML, base64 and file outputs. QR code, PDF417 and Data Matrix are
//! decoded again with the independent `rxing` reader.

use laravel_barcode::{Barcode, EccLevel, Error, Symbology};

#[cfg(all(feature = "png", any(feature = "qrcode", feature = "pdf417", feature = "datamatrix")))]
fn read_back(barcode: &Barcode, format: rxing::BarcodeFormat, data: &str) -> String {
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
        .expect("the reader should find the code")
        .getText()
        .to_owned()
}

#[cfg(feature = "qrcode")]
mod qr {
    use super::*;

    const URL: &str = "https://example.com/orders/12345?ref=barcode&lang=en";

    #[test]
    fn the_grid_is_square_and_has_the_finder_patterns() {
        let encoded = Barcode::new(Symbology::QrCode).encode("HELLO").unwrap();

        assert!(encoded.is_matrix());
        // Version 1 is 21 x 21 modules.
        assert_eq!((encoded.columns(), encoded.rows()), (21, 21));
        assert_eq!(encoded.modules().len(), 21 * 21);
        assert_eq!(encoded.text(), "HELLO");

        // The 7 x 7 finder pattern in the top left corner: dark ring, light ring, 3 x 3 core.
        let at = |x: usize, y: usize| encoded.modules()[y * 21 + x];

        assert!((0..7).all(|i| at(i, 0) && at(0, i) && at(i, 6) && at(6, i)));
        assert!((1..6).all(|i| !at(i, 1) && !at(1, i)));
        assert!((2..5).all(|x| (2..5).all(|y| at(x, y))));
    }

    #[test]
    fn higher_error_correction_needs_a_bigger_symbol() {
        let size = |level| {
            Barcode::new(Symbology::QrCode)
                .ecc_level(level)
                .encode(URL)
                .unwrap()
                .columns()
        };
        let (l, m, q, h) = (
            size(EccLevel::L),
            size(EccLevel::M),
            size(EccLevel::Q),
            size(EccLevel::H),
        );

        assert!(l <= m && m <= q && q <= h, "{l} {m} {q} {h}");
        assert!(l < h);
    }

    #[test]
    fn empty_data_is_an_error() {
        assert!(matches!(
            Barcode::new(Symbology::QrCode).encode(""),
            Err(Error::InvalidLength { .. })
        ));
    }

    #[test]
    fn too_much_data_is_an_error() {
        let huge = "x".repeat(4000);

        assert!(matches!(
            Barcode::new(Symbology::QrCode).ecc_level(EccLevel::H).encode(&huge),
            Err(Error::Encode(_))
        ));
    }

    #[cfg(feature = "png")]
    #[test]
    fn every_error_correction_level_scans() {
        for level in [EccLevel::L, EccLevel::M, EccLevel::Q, EccLevel::H] {
            let barcode = Barcode::new(Symbology::QrCode).ecc_level(level).module_width(4);

            assert_eq!(read_back(&barcode, rxing::BarcodeFormat::QR_CODE, URL), URL, "{level}");
        }

        // Unicode survives too.
        let barcode = Barcode::new(Symbology::QrCode).module_width(4);

        assert_eq!(
            read_back(&barcode, rxing::BarcodeFormat::QR_CODE, "Merhaba D\u{fc}nya"),
            "Merhaba D\u{fc}nya"
        );
    }

    #[test]
    fn module_size_color_and_quiet_zone_apply() {
        // 21 modules + 2 x 4 quiet zone = 29 modules at 3 x 5 pixels.
        let svg = Barcode::new(Symbology::QrCode)
            .module_width(3)
            .module_height(5)
            .foreground(laravel_barcode::Color::from_hex("#112233").unwrap())
            .svg("HELLO")
            .unwrap();

        assert!(
            svg.contains("width=\"87\" height=\"145\" viewBox=\"0 0 87 145\""),
            "{svg}"
        );
        assert!(svg.contains("<path fill=\"#112233\""));
        assert!(!svg.contains("<text"), "2D codes print no text line");

        let tight = Barcode::new(Symbology::QrCode)
            .module_width(2)
            .matrix_quiet_zone(0)
            .svg("HELLO")
            .unwrap();

        assert!(tight.contains("width=\"42\" height=\"42\""), "{tight}");
    }

    #[test]
    fn the_module_height_defaults_to_the_width() {
        let svg = Barcode::new(Symbology::QrCode).module_width(2).svg("HELLO").unwrap();

        assert!(svg.contains("width=\"58\" height=\"58\""), "{svg}");
    }

    #[cfg(feature = "png")]
    #[test]
    fn png_has_the_expected_pixel_size() {
        let bytes = Barcode::new(Symbology::QrCode).module_width(2).png("HELLO").unwrap();
        let reader = png::Decoder::new(std::io::Cursor::new(bytes.as_slice()))
            .read_info()
            .unwrap();

        assert_eq!((reader.info().width, reader.info().height), (58, 58));
    }
}

#[cfg(feature = "pdf417")]
mod pdf417 {
    use super::*;

    #[test]
    fn the_symbol_has_start_and_stop_patterns() {
        let encoded = Barcode::new(Symbology::Pdf417).encode("PDF417 Demo Payload").unwrap();

        assert!(encoded.is_matrix());
        assert!(encoded.columns() > 60 && encoded.rows() >= 3);

        // Every row starts with the 8 module start pattern 11111111 0101 0000 (81111113) and ends
        // with the 7 module stop pattern 1111111 0100010 1 (71131111 + 1).
        let first = &encoded.modules()[..encoded.columns()];
        let start: Vec<bool> = "11111111010101000".bytes().map(|b| b == b'1').collect();

        assert_eq!(&first[..17], start.as_slice());
        assert!(first[encoded.columns() - 1]);
    }

    #[cfg(feature = "png")]
    #[test]
    fn it_scans() {
        let barcode = Barcode::new(Symbology::Pdf417).module_width(2);

        assert_eq!(
            read_back(&barcode, rxing::BarcodeFormat::PDF_417, "PDF417 Demo Payload"),
            "PDF417 Demo Payload"
        );

        let long = "Line one\nLine two with numbers 0123456789 and symbols !@#$%^&*()";

        assert_eq!(read_back(&barcode, rxing::BarcodeFormat::PDF_417, long), long);
    }
}

#[cfg(feature = "datamatrix")]
mod data_matrix {
    use super::*;

    #[test]
    fn the_symbol_has_the_l_shaped_finder_and_the_clock_track() {
        let encoded = Barcode::new(Symbology::DataMatrix).encode("DM-DEMO-12345").unwrap();
        let (columns, rows) = (encoded.columns(), encoded.rows());
        let at = |x: usize, y: usize| encoded.modules()[y * columns + x];

        // 16 x 16 modules fit these 13 characters (the digits pack two per codeword). Solid left column and bottom row, alternating top row
        // and right column.
        assert_eq!((columns, rows), (16, 16));
        assert!((0..rows).all(|y| at(0, y)));
        assert!((0..columns).all(|x| at(x, rows - 1)));
        assert!((0..columns).all(|x| at(x, 0) == (x % 2 == 0)));
        assert!((0..rows).all(|y| at(columns - 1, y) == (y % 2 == 1)));
    }

    #[cfg(feature = "png")]
    #[test]
    fn it_scans() {
        let barcode = Barcode::new(Symbology::DataMatrix).module_width(5);

        assert_eq!(
            read_back(&barcode, rxing::BarcodeFormat::DATA_MATRIX, "DM-DEMO-12345"),
            "DM-DEMO-12345"
        );
        assert_eq!(
            read_back(
                &barcode,
                rxing::BarcodeFormat::DATA_MATRIX,
                "https://example.com/very/long/url?with=params"
            ),
            "https://example.com/very/long/url?with=params"
        );
    }
}

#[cfg(not(feature = "qrcode"))]
#[test]
fn qr_without_the_feature_is_a_typed_error() {
    assert!(matches!(
        Barcode::new(Symbology::QrCode).encode("x"),
        Err(Error::FeatureDisabled { feature: "qrcode", .. })
    ));
}

// ---- HTML, base64 and files -----------------------------------------------------------------

#[test]
fn html_is_a_positioned_container_of_bar_divs() {
    let html = Barcode::new(Symbology::Ean13)
        .module_width(1)
        .height(30)
        .quiet_zone(0)
        .foreground(laravel_barcode::Color::from_hex("#ff0000").unwrap())
        .html("4006381333931")
        .unwrap();

    assert!(
        html.starts_with("<div style=\"font-size:0;position:relative;width:95px;height:46px;"),
        "{html}"
    );
    assert!(html.contains("background-color:#ffffff;"));
    assert!(html.contains(
        "<div style=\"background-color:#ff0000;position:absolute;left:0px;top:0px;width:1px;height:30px;\"></div>"
    ));
    assert!(html.contains(">4006381333931</div>"), "text line");
    assert!(html.ends_with("</div>"));
}

#[test]
fn html_without_text_or_background() {
    let html = Barcode::new(Symbology::Code128)
        .show_text(false)
        .background(laravel_barcode::Color::TRANSPARENT)
        .html("a&b")
        .unwrap();

    assert!(!html.contains("background-color:#ffffff"));
    assert!(!html.contains("monospace"));
}

#[cfg(feature = "qrcode")]
#[test]
fn html_of_a_qr_code_merges_runs_into_fewer_divs() {
    let encoded = Barcode::new(Symbology::QrCode).encode("HELLO").unwrap();
    let html = Barcode::new(Symbology::QrCode).module_width(4).html("HELLO").unwrap();
    let dark = encoded.modules().iter().filter(|dark| **dark).count();

    assert!(html.matches("position:absolute").count() < dark);
    assert!(html.contains("width:116px;height:116px;"), "(21 + 8) * 4");
}

#[cfg(feature = "png")]
#[test]
fn png_base64_has_no_data_uri_prefix() {
    let barcode = Barcode::new(Symbology::Code128);
    let base64 = barcode.png_base64("x").unwrap();

    assert!(base64.starts_with("iVBORw0KGgo"));
    assert_eq!(
        barcode.png_data_uri("x").unwrap(),
        format!("data:image/png;base64,{base64}")
    );
}

#[cfg(feature = "png")]
#[test]
fn files_are_written_and_their_path_returned() {
    let dir = std::env::temp_dir().join(format!("laravel-barcode-test-{}", std::process::id()));

    std::fs::create_dir_all(&dir).unwrap();

    let barcode = Barcode::new(Symbology::Ean13);
    let png = barcode.write_png("4006381333931", dir.join("a.png")).unwrap();
    let svg = barcode.write_svg("4006381333931", dir.join("a.svg")).unwrap();

    assert_eq!(&std::fs::read(&png).unwrap()[..4], b"\x89PNG");
    assert!(std::fs::read_to_string(&svg).unwrap().starts_with("<?xml"));
    assert!(matches!(
        barcode.write_png("4006381333931", dir.join("missing").join("a.png")),
        Err(Error::Io(_))
    ));

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn symbology_names_parse_like_milon_types() {
    for (name, symbology) in [
        ("QRCODE", Symbology::QrCode),
        ("PDF417", Symbology::Pdf417),
        ("DATAMATRIX", Symbology::DataMatrix),
        ("C39E+", Symbology::Code39ExtendedChecksum),
        ("EAN2", Symbology::Ean2),
        ("GS1-128", Symbology::Gs1128),
        ("PHARMA2T", Symbology::Pharmacode2Track),
        ("imb", Symbology::Imb),
        ("MSI+", Symbology::MsiChecksum),
    ] {
        assert_eq!(name.parse::<Symbology>().unwrap(), symbology, "{name}");
    }

    assert_eq!("l".parse::<EccLevel>().unwrap(), EccLevel::L);
    assert!("x".parse::<EccLevel>().is_err());
    assert!(Symbology::QrCode.is_matrix() && !Symbology::Code128.is_matrix());
}
