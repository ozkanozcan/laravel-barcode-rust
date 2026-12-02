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
use laravel_barcode::{BarcodeFactory, BarcodeServiceProvider, Symbology};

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

        Ok::<_, laravel::Error>(())
    })
    .await?;

    println!("Wrote sku.svg and ean13.png");

    Ok(())
}
