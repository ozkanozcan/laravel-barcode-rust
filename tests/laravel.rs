//! The Laravel Rust integration: provider, config section, container, responses and view functions.
#![cfg(feature = "laravel")]

use laravel::foundation::ApplicationBuilder;
use laravel::testing::prelude::*;
use laravel_barcode::{BarcodeConfig, BarcodeFactory, BarcodeServiceProvider, Color, EccLevel, Symbology};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(BarcodeServiceProvider);
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test]
async fn the_config_section_has_the_documented_defaults() {
    let app = configure().create();
    let section = app.config().section::<BarcodeConfig>().clone();

    assert_eq!(section.symbology, Symbology::Code128);
    assert_eq!(section.module_width, 2);
    assert_eq!(section.height, 60);
    assert_eq!(section.quiet_zone, 10);
    assert_eq!(section.foreground, Color::BLACK);
    assert_eq!(section.background, Color::WHITE);
    assert!(section.show_text);
    assert_eq!(section.matrix_quiet_zone, None);
    assert_eq!(section.module_height, None);
    assert_eq!(section.ecc_level, EccLevel::M);
}

#[laravel::test]
async fn the_config_section_reads_the_environment() {
    let app = configure()
        .with_envs([
            ("BARCODE_TYPE", "EAN13"),
            ("BARCODE_WIDTH", "3"),
            ("BARCODE_HEIGHT", "90"),
            ("BARCODE_MARGIN", "4"),
            ("BARCODE_FOREGROUND", "#112233"),
            ("BARCODE_BACKGROUND", "#ffffff00"),
            ("BARCODE_SHOW_TEXT", "false"),
        ])
        .create();
    let section = app.config().section::<BarcodeConfig>().clone();

    assert_eq!(section.symbology, Symbology::Ean13);
    assert_eq!(section.module_width, 3);
    assert_eq!(section.height, 90);
    assert_eq!(section.quiet_zone, 4);
    assert_eq!(section.foreground, Color::rgb(0x11, 0x22, 0x33));
    assert_eq!(section.background, Color::TRANSPARENT);
    assert!(!section.show_text);

    // 95 modules + 2 x 4 quiet zone = 103 modules at 3 px.
    let svg = section.builder().svg("4006381333931").unwrap();

    assert!(svg.contains("width=\"309\" height=\"90\""), "{svg}");
    assert!(!svg.contains("<text"));
}

#[laravel::test]
async fn two_dimensional_settings_come_from_the_environment() {
    let app = configure()
        .with_envs([
            ("BARCODE_TYPE", "QRCODE"),
            ("BARCODE_WIDTH", "3"),
            ("BARCODE_MARGIN_2D", "2"),
            ("BARCODE_MODULE_HEIGHT", "5"),
            ("BARCODE_ECC", "H"),
        ])
        .create();
    let section = app.config().section::<BarcodeConfig>().clone();

    assert_eq!(section.symbology, Symbology::QrCode);
    assert_eq!(section.matrix_quiet_zone, Some(2));
    assert_eq!(section.module_height, Some(5));
    assert_eq!(section.ecc_level, EccLevel::H);

    // 21 modules + 2 x 2 quiet zone = 25 modules at 3 x 5 pixels.
    let svg = section.builder().svg("HELLO").unwrap();

    assert!(svg.contains("width=\"75\" height=\"125\""), "{svg}");
}

#[laravel::test(app = create)]
async fn the_factory_is_resolved_and_applies_the_config(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<BarcodeFactory>().await;
    let default = factory.make().svg("Hello")?;
    let ean = factory.make_for(Symbology::Ean13).svg("4006381333931")?;

    assert!(default.contains(">Hello</text>"));
    assert!(ean.contains(">4006381333931</text>"));

    Ok(())
}

#[laravel::test(app = create)]
async fn the_svg_response_has_the_right_content_type_and_body(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<BarcodeFactory>().await;
    let response = factory.make().svg_response("ORDER-42")?;

    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["content-type"], "image/svg+xml");

    let body = axum::body::to_bytes(response.into_http().into_body(), usize::MAX)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))?;

    assert!(body.starts_with(b"<?xml"));

    Ok(())
}

#[laravel::test(app = create)]
async fn the_html_response_has_the_right_content_type(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<BarcodeFactory>().await;
    let response = factory.make_for(Symbology::Ean13).html_response("4006381333931")?;

    assert_eq!(response.headers()["content-type"], "text/html; charset=utf-8");

    let body = axum::body::to_bytes(response.into_http().into_body(), usize::MAX)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))?;

    assert!(body.starts_with(b"<div style=\"font-size:0;position:relative;"));

    Ok(())
}

#[cfg(feature = "png")]
#[laravel::test(app = create)]
async fn the_png_response_has_the_right_content_type_and_body(app: Application) -> laravel::Result<()> {
    let factory = app.resolve::<BarcodeFactory>().await;
    let response = factory.make().png_response("ORDER-42")?;

    assert_eq!(response.headers()["content-type"], "image/png");

    let body = axum::body::to_bytes(response.into_http().into_body(), usize::MAX)
        .await
        .map_err(|error| laravel::Error::from(std::io::Error::other(error)))?;

    assert_eq!(&body[..8], b"\x89PNG\r\n\x1a\n");

    Ok(())
}

#[cfg(feature = "minijinja")]
mod views {
    use super::*;
    use laravel::view::view;

    fn with_views() -> Application {
        configure()
            .with_views(|views, _| {
                views.namespace("bc", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
            })
            .create()
    }

    #[laravel::test(app = with_views)]
    async fn the_barcode_function_renders_inline_svg_that_is_not_escaped(app: Application) -> laravel::Result<()> {
        let _ = &app;
        let html = view("bc::demo", ()).render()?.into_string();

        assert!(html.contains("<svg xmlns=\"http://www.w3.org/2000/svg\""), "{html}");
        assert!(html.contains("height=\"40\""));
        assert!(html.contains("fill=\"#ff0000\""));
        assert!(!html.contains("&lt;svg"));
        assert!(!html.contains("4006381333931</text>"), "text=false hides the code");

        Ok(())
    }

    #[laravel::test(app = with_views)]
    async fn the_barcode_uri_function_renders_a_data_uri(app: Application) -> laravel::Result<()> {
        let _ = &app;
        let html = view("bc::demo", ()).render()?.into_string();

        assert!(html.contains("<img src=\"data:image/svg+xml;base64,"), "{html}");

        Ok(())
    }

    #[cfg(all(feature = "qrcode", feature = "pdf417", feature = "datamatrix", feature = "png"))]
    #[laravel::test(app = with_views)]
    async fn the_two_dimensional_functions_render(app: Application) -> laravel::Result<()> {
        let _ = &app;
        let html = view("bc::two_d", ()).render()?.into_string();

        // QR code at 4 px: (25 + 8) * 4 = 132 pixels, in the requested color.
        assert!(html.contains("width=\"132\" height=\"132\""), "{html}");
        assert!(html.contains("fill=\"#003366\""));
        assert!(html.contains("<img src=\"data:image/svg+xml;base64,"));
        assert!(html.contains("position:absolute"), "barcode_html");
        assert!(
            html.contains("<img src=\"data:image/png;base64,iVBORw0KGgo"),
            "barcode_png"
        );
        assert_eq!(
            html.matches("<svg ").count(),
            4,
            "qrcode, datamatrix, pdf417 and barcode(type=QRCODE)"
        );
        assert!(!html.contains("&lt;svg"));

        Ok(())
    }

    #[laravel::test(app = with_views)]
    async fn a_fixed_type_function_rejects_the_type_argument(app: Application) -> laravel::Result<()> {
        let _ = &app;

        assert!(view("bc::bad_type", ()).render().is_err());

        Ok(())
    }

    #[laravel::test(app = with_views)]
    async fn invalid_data_fails_the_render(app: Application) -> laravel::Result<()> {
        let _ = &app;

        assert!(view("bc::broken", ()).render().is_err());

        Ok(())
    }
}
