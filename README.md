# laravel-barcode

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

Barcodes for [Laravel Rust](https://laravel.com/rust): 1D codes (Code 128, Code 39, EAN, UPC, ITF, MSI, postal codes and
more), QR codes, PDF417 and Data Matrix, as SVG, PNG, HTML and base64, with typed validation errors, a config section,
view functions and response helpers. It is the Rust counterpart of the PHP package
[`milon/barcode`](https://github.com/milon/barcode) (`DNS1D` and `DNS2D`). The builder works without the framework too.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core builder does not depend on the framework.

## Installation

```shell
cargo add laravel-barcode
```

Without Laravel Rust, SVG only (smallest build, 1D codes only):

```shell
cargo add laravel-barcode --no-default-features
```

Add the two-dimensional codes you need back with `--features qrcode`, `pdf417` or `datamatrix`.

## Register the provider

Laravel Rust has no package auto-discovery. Add the provider in `src/app.rs`:

```rust
use laravel::Application;
use laravel_barcode::BarcodeServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(BarcodeServiceProvider);
})
```

The provider registers the `barcode` config section, a `BarcodeFactory` singleton and the view functions.

## Configuration

Defaults come from the environment. Put them in `.env`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `BARCODE_TYPE` | `C128` | Default type, see the table below. |
| `BARCODE_WIDTH` | `2` | Width of the narrowest bar (1D) or of one module (2D) in pixels. |
| `BARCODE_HEIGHT` | `60` | Bar height of 1D codes in pixels. |
| `BARCODE_MARGIN` | `10` | Quiet zone on each side of 1D codes, in modules. |
| `BARCODE_MARGIN_2D` | unset | Border around 2D codes, in modules. Unset: 4 for QR, 2 for PDF417, 1 for Data Matrix. |
| `BARCODE_MODULE_HEIGHT` | unset | Module height of 2D codes in pixels. Unset: the same as `BARCODE_WIDTH`. |
| `BARCODE_ECC` | `M` | QR error correction level: `L`, `M`, `Q` or `H`. |
| `BARCODE_FOREGROUND` | `#000000` | Bar color (`#rgb`, `#rrggbb`, `#rrggbbaa`). |
| `BARCODE_BACKGROUND` | `#ffffff` | Background color, `#ffffff00` for transparent. |
| `BARCODE_SHOW_TEXT` | `true` | Print the code below the bars of 1D codes in SVG and HTML output. |

To change one field in code use `config.section_mut::<BarcodeConfig>()`.

## Types

Names follow `milon/barcode`; lowercase and descriptive aliases (`code128`, `ean-13`, `upc-a`, `itf`, `qr`) parse too.
Every type of the PHP package is available.

| Type | `Symbology` | Data |
| --- | --- | --- |
| `C128` | `Code128` | ASCII 0 to 127, character sets chosen automatically. |
| `C128A` / `C128B` / `C128C` | `Code128A` / `Code128B` / `Code128C` | One forced character set. C needs an even number of digits. |
| `GS1-128` | `Gs1128` | GS1 Application Identifiers as `(01)09501101530003(17)140704(10)AB-123`. FNC1 is placed for you, GTIN and SSCC check digits and dates are verified. |
| `C39` | `Code39` | `0-9 A-Z - . space $ / + %`, lowercase is uppercased. |
| `C39+` | `Code39Checksum` | Code 39 plus a modulo 43 check character. |
| `C39E` / `C39E+` | `Code39Extended` / `Code39ExtendedChecksum` | Full ASCII through `$ % / +` pairs, without and with the modulo 43 check character. |
| `C93` | `Code93` | Same characters as Code 39, two check characters added automatically. |
| `EAN13` | `Ean13` | 12 digits, or 13 with the check digit. |
| `EAN8` | `Ean8` | 7 digits, or 8 with the check digit. |
| `UPCA` | `UpcA` | 11 digits, or 12 with the check digit. |
| `UPCE` | `UpcE` | 6 digits, 7 (number system first), 8 (with check digit), or a compressible UPC-A of 11 or 12 digits. Number system 0 or 1. |
| `EAN2` / `EAN5` | `Ean2` / `Ean5` | The 2 and 5 digit supplements (issue number, price). |
| `I25` | `Itf` | An even number of digits. |
| `I25+` | `ItfChecksum` | An odd number of digits, a check digit is appended. |
| `S25` / `S25+` | `Standard2of5` / `Standard2of5Checksum` | Digits, without and with an appended check digit. |
| `CODABAR` | `Codabar` | `0-9 - $ : / . +`, optionally between start and stop characters `A` to `D` (`A` is used otherwise). |
| `CODE11` | `Code11` | Digits and `-`. The C check digit is added, and the K check digit from 10 characters. |
| `MSI` / `MSI+` | `Msi` / `MsiChecksum` | Digits. `MSI+` adds the IBM modulo 11 check digit (a value of 10 is written as `10`). |
| `PHARMA` | `Pharmacode` | An integer from 3 to 131070. |
| `PHARMA2T` | `Pharmacode2Track` | An integer from 4 to 64570080 (two tracks). |
| `POSTNET` / `PLANET` | `Postnet` / `Planet` | Digits, the check digit and the frame bars are added. |
| `RMS4CC` | `Rms4cc` | Royal Mail 4-State Customer Code, `0-9 A-Z`. Start, stop and check character are added. |
| `KIX` | `Kix` | Dutch KIX, `0-9 A-Z`, the same bars without start, stop and check. |
| `IMB` | `Imb` | USPS Intelligent Mail: 20 digit tracking code, optionally `-` and a 5, 9 or 11 digit routing code. |
| `QRCODE` | `QrCode` | Any text. Error correction `L`, `M`, `Q` or `H` through `ecc_level`. |
| `PDF417` | `Pdf417` | Text, including long payloads. |
| `DATAMATRIX` | `DataMatrix` | Text (ECC 200). |

`Symbology::ALL` lists every type, for pickers and exhaustive tests.

Not ported: JPEG output (`getBarcodeJPG`/`getBarcodeJPGPath`), the centered QR logo option and the EAN/UPC digit
layout of the printed text (the digits are printed in one line below the bars). PNG, SVG, HTML and base64 are covered.

## Usage in Laravel Rust

Return an image from a handler:

```rust
use laravel::container::Inject;
use laravel::http::Response;
use laravel_barcode::{BarcodeFactory, Symbology};

async fn label(factory: Inject<BarcodeFactory>) -> laravel::Result<Response> {
    Ok(factory.make_for(Symbology::Ean13).svg_response("4006381333931")?)
}

async fn label_png(factory: Inject<BarcodeFactory>) -> laravel::Result<Response> {
    Ok(factory.make().png_response("SKU-0042")?)
}
```

`svg_response` sends `image/svg+xml`, `png_response` sends `image/png` and `html_response` sends `text/html`. A bad code makes the `?` return an error, so
an invalid barcode is never drawn.

In a MiniJinja view (the `minijinja` feature, on by default):

```html
{{ barcode(sku, type="C128", height=50) }}
<img src="{{ barcode_uri(ean, type="EAN13", text=false) }}" alt="EAN">
{{ qrcode(url, width=4, ecc="Q") }}
<img src="{{ qrcode_uri(url) }}" alt="QR code">
{{ barcode_html(sku) }}
<img src="{{ barcode_png(sku) }}" alt="barcode">
```

| Function | Returns |
| --- | --- |
| `barcode(data, ..)` | The inline `<svg>` element, unescaped. |
| `barcode_uri(data, ..)` | An SVG `data:` URI. |
| `barcode_html(data, ..)` | The `div` based HTML. |
| `barcode_png(data, ..)` | A PNG `data:` URI (`png` feature). |
| `qrcode`, `datamatrix`, `pdf417` and their `_uri` forms | Like `barcode` and `barcode_uri` with the type fixed. |

Keyword arguments override the configured defaults: `type` (not on the fixed type functions), `width`, `height`,
`module_height`, `margin`, `color`, `background`, `text`, `ecc`. Invalid data or options fail the render.

## Usage in plain Rust

```rust
use laravel_barcode::{Barcode, Color, EccLevel, Error, Symbology};

let svg = Barcode::new(Symbology::Ean13)
    .module_width(2)
    .height(80)
    .foreground(Color::from_hex("#111827")?)
    .svg("400638133393")?; // the check digit 1 is computed

let png: Vec<u8> = Barcode::new(Symbology::Code128).png("SKU-0042")?;
let base64: String = Barcode::new(Symbology::Code128).png_base64("SKU-0042")?; // like getBarcodePNG()
let html: String = Barcode::new(Symbology::Code39).html("CODE39DEMO")?;       // like getBarcodeHTML()

// Two-dimensional codes size per module, like $w and $h of DNS2D.
let qr = Barcode::new(Symbology::QrCode)
    .module_width(6)
    .ecc_level(EccLevel::Q)
    .background(Color::WHITE)
    .svg("https://laravel.com/rust")?;
let matrix = Barcode::new(Symbology::DataMatrix).module_width(5).png("DM-DEMO-12345")?;
let pdf417 = Barcode::new(Symbology::Pdf417).module_width(2).module_height(6).svg("PDF417 payload")?;

Barcode::new(Symbology::Gs1128).svg("(01)09501101530003(17)140704(10)AB-123")?;
Barcode::new(Symbology::Imb).svg("01234567094987654321-01234567891")?;

// Files, like getBarcodePNGPath().
Barcode::new(Symbology::QrCode).write_png("https://example.com", "storage/qr.png")?;

match Barcode::new(Symbology::Ean13).svg("4006381333932") {
    Err(Error::Checksum { expected, actual, .. }) => println!("expected {expected}, got {actual}"),
    other => println!("{other:?}"),
}
```

Errors are typed: `InvalidCharacter` (with the position), `InvalidLength`, `Checksum`, `TooLarge`, `FeatureDisabled`.
`Barcode::encode(..)` returns the module pattern and readable text without drawing anything (`modules()`, `columns()`,
`rows()`, `is_matrix()`).

SVG output scales cleanly and prints the code below the bars of 1D codes (turn it off with `show_text(false)`). PNG
output is a plain RGBA image of the bars and never prints text, because the crate ships no font. HTML output is a
relatively positioned `div` with one `div` per bar run, for places where images are not allowed, such as email.
`quiet_zone(..)` sets the margin of 1D codes and `matrix_quiet_zone(..)` the border of 2D codes.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `png` | yes | PNG output through the small [`png`](https://crates.io/crates/png) crate. |
| `qrcode` | yes | QR codes through the [`qrcode`](https://crates.io/crates/qrcode) crate. |
| `pdf417` | yes | PDF417 through the [`rxing`](https://crates.io/crates/rxing) crate. |
| `datamatrix` | yes | Data Matrix through the [`rxing`](https://crates.io/crates/rxing) crate. |
| `laravel` | yes | Config section, provider, factory, response helpers. |
| `minijinja` | yes | `barcode(..)` and `barcode_uri(..)` view functions (needs `laravel`). |

The bar patterns of Code 128, Code 39, Code 93, EAN-13, EAN-8, 2 of 5 and Codabar come from the
[`barcoders`](https://crates.io/crates/barcoders) crate with its default features turned off. All other 1D and 4-state
symbologies are encoded by this crate from the public specifications. This crate validates data, verifies check
digits, picks Code 128 character sets and draws the bars, so there is no `image` dependency tree. A 2D code whose
feature is off returns `Error::FeatureDisabled`.

## Testing

```shell
cargo test
cargo test --no-default-features
```

The encoding and check digit vectors come from the specifications (for example the USPS-B-3200 Intelligent Mail
example, the Royal Mail check character example and the UPC-E example of the UPC standard). Code 128, Code 39, Code
93, EAN, UPC-A, UPC-E, ITF, Codabar, GS1-128, QR code, PDF417 and Data Matrix are round-tripped through the
independent reader [`rxing`](https://crates.io/crates/rxing) (a port of ZXing), so the PNG output is proven to scan.
No external service is used. The integration tests boot a testing
`Application` with the provider.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-barcode-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE) and [NOTICE](NOTICE). `milon/barcode` is by Nuruzzaman Milon (LGPL-3.0); this crate
contains none of its code and implements every symbology from the public specifications. `rxing` is Apache-2.0.
