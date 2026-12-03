//! Generates barcodes from the container's configured defaults and writes them to disk.
//!
//! ```shell
//! BARCODE_HEIGHT=80 cargo run --example generate
//! ```
//!
//! In a real application the provider is registered in `src/app.rs` and a handler returns
//! `factory.make().svg_response(..)?` or `png_response(..)?`; this example boots a minimal
//! application and saves the images instead.

use laravel::Application;
use laravel_barcode::{BarcodeFactory, BarcodeServiceProvider, EccLevel, Symbology};

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(BarcodeServiceProvider);
        })
        .create();

    app.scope(async || {
        let factory = laravel::resolve::<BarcodeFactory>().await?;

        let sku = factory.make().svg("SKU-0042")?;
        std::fs::write("sku.svg", sku)?;

        // The check digit is computed from 12 digits (or verified when you pass 13).
        let ean = factory.make_for(Symbology::Ean13).png("400638133393")?;
        std::fs::write("ean13.png", ean)?;

        // Two-dimensional codes size per module: 6 x 6 pixels here.
        let qr = factory
            .make_for(Symbology::QrCode)
            .module_width(6)
            .ecc_level(EccLevel::Q)
            .svg("https://laravel.com/rust")?;
        std::fs::write("qr.svg", qr)?;

        // The div based HTML works in email clients; PNG as base64 is what getBarcodePNG() returns.
        let html = factory.make_for(Symbology::Code39).html("CODE39DEMO")?;
        std::fs::write("code39.html", html)?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    println!("Wrote sku.svg, ean13.png, qr.svg and code39.html");

    Ok(())
}
