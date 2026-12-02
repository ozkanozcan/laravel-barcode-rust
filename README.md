# laravel-barcode

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. See [all OzSuite packages](#ozsuite-packages).

1D barcodes for [Laravel Rust](https://laravel.com/rust): Code 128, Code 39, Code 93, EAN-13, EAN-8, UPC-A,
Interleaved 2 of 5 and Codabar as SVG and PNG, with typed validation errors, a config section, view functions and
response helpers. It is the Rust counterpart of the PHP package [`milon/barcode`](https://github.com/milon/barcode)
(`DNS1D`). The builder works without the framework too.

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x) is in beta and its API may change before 1.0. All framework
> code in this crate lives in the `integration` module behind the `laravel` feature, so a framework change only
> touches that layer. The core builder does not depend on the framework.

## Installation

```shell
cargo add laravel-barcode
```

Without Laravel Rust, SVG only (smallest build):

```shell
cargo add laravel-barcode --no-default-features
```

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
| `BARCODE_WIDTH` | `2` | Width of the narrowest bar in pixels. |
| `BARCODE_HEIGHT` | `60` | Bar height in pixels. |
| `BARCODE_MARGIN` | `10` | Quiet zone on each side, in modules. |
| `BARCODE_FOREGROUND` | `#000000` | Bar color (`#rgb`, `#rrggbb`, `#rrggbbaa`). |
| `BARCODE_BACKGROUND` | `#ffffff` | Background color, `#ffffff00` for transparent. |
| `BARCODE_SHOW_TEXT` | `true` | Print the code below the bars in SVG output. |

To change one field in code use `config.section_mut::<BarcodeConfig>()`.

## Types

Names follow `milon/barcode`; lowercase and descriptive aliases (`code128`, `ean-13`, `upc-a`, `itf`) parse too.

| Type | `Symbology` | Data |
| --- | --- | --- |
| `C128` | `Code128` | ASCII 0 to 127, character sets chosen automatically. |
| `C128A` / `C128B` / `C128C` | `Code128A` / `Code128B` / `Code128C` | One forced character set. C needs an even number of digits. |
| `C39` | `Code39` | `0-9 A-Z - . space $ / + %`, lowercase is uppercased. |
| `C39+` | `Code39Checksum` | Code 39 plus a modulo 43 check character. |
| `C93` | `Code93` | Same characters as Code 39, two check characters added automatically. |
| `EAN13` | `Ean13` | 12 digits, or 13 with the check digit. |
| `EAN8` | `Ean8` | 7 digits, or 8 with the check digit. |
| `UPCA` | `UpcA` | 11 digits, or 12 with the check digit. |
| `I25` | `Itf` | An even number of digits. |
| `I25+` | `ItfChecksum` | An odd number of digits, a check digit is appended. |
| `S25` | `Standard2of5` | Digits. |
| `CODABAR` | `Codabar` | `0-9 - $ : / . +`, optionally between start and stop characters `A` to `D` (`A` is used otherwise). |

Not ported: Code 11, MSI, Postnet, Planet, RMS4CC, KIX, IMB, EAN supplements, UPC-E and the 2D types of `DNS2D` (use
[`laravel-qrcode`](https://crates.io/crates/laravel-qrcode) for QR codes).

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

`svg_response` sends `image/svg+xml`, `png_response` sends `image/png`. A bad code makes the `?` return an error, so
an invalid barcode is never drawn.

In a MiniJinja view (the `minijinja` feature, on by default):

```html
{{ barcode(sku, type="C128", height=50) }}
<img src="{{ barcode_uri(ean, type="EAN13", text=false) }}" alt="EAN">
```

`barcode` inlines the `<svg>` element unescaped, `barcode_uri` returns an SVG `data:` URI. Keyword arguments override
the configured defaults: `type`, `width`, `height`, `margin`, `color`, `background`, `text`. Invalid data or options
fail the render.

## Usage in plain Rust

```rust
use laravel_barcode::{Barcode, Color, Error, Symbology};

let svg = Barcode::new(Symbology::Ean13)
    .module_width(2)
    .height(80)
    .foreground(Color::from_hex("#111827")?)
    .svg("400638133393")?; // the check digit 1 is computed

let png: Vec<u8> = Barcode::new(Symbology::Code128).png("SKU-0042")?;

match Barcode::new(Symbology::Ean13).svg("4006381333932") {
    Err(Error::Checksum { expected, actual, .. }) => println!("expected {expected}, got {actual}"),
    other => println!("{other:?}"),
}
```

Errors are typed: `InvalidCharacter` (with the position), `InvalidLength`, `Checksum`, `TooLarge`.
`Barcode::encode(..)` returns the bar pattern and readable text without drawing anything.

SVG output scales cleanly and prints the code below the bars (turn it off with `show_text(false)`). PNG output is a
plain RGBA image of the bars and never prints text, because the crate ships no font.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `png` | yes | PNG output through the small [`png`](https://crates.io/crates/png) crate. |
| `laravel` | yes | Config section, provider, factory, response helpers. |
| `minijinja` | yes | `barcode(..)` and `barcode_uri(..)` view functions (needs `laravel`). |

The bar patterns come from the [`barcoders`](https://crates.io/crates/barcoders) crate with its default features
turned off. This crate validates data, verifies check digits, picks Code 128 character sets and draws the bars, so
there is no `image` dependency tree.

## Testing

```shell
cargo test
cargo test --no-default-features
```

Every symbology is round-tripped through the independent reader [`rxing`](https://crates.io/crates/rxing) (a port of
ZXing), so the PNG output is proven to scan. No external service is used. The integration tests boot a testing
`Application` with the provider.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan.

| Crate | What it does |
|---|---|
| [laravel-telegram](https://crates.io/crates/laravel-telegram) | Telegram Bot notification channel |
| [laravel-whatsapp](https://crates.io/crates/laravel-whatsapp) | WhatsApp Business Cloud API notification channel |
| [laravel-twilio](https://crates.io/crates/laravel-twilio) | Twilio SMS, MMS, WhatsApp and voice notifications |
| [laravel-netgsm](https://crates.io/crates/laravel-netgsm) | NetGSM SMS notifications (Turkey) |
| [laravel-iletimerkezi](https://crates.io/crates/laravel-iletimerkezi) | İleti Merkezi SMS notifications (Turkey) |
| [laravel-qrcode](https://crates.io/crates/laravel-qrcode) | QR codes as SVG or PNG |
| **laravel-barcode** | 1D barcodes: Code 128, EAN, UPC and more |
| [laravel-sqids](https://crates.io/crates/laravel-sqids) | Short, unique ids with Sqids |
| [laravel-hashids](https://crates.io/crates/laravel-hashids) | Hashids, compatible with PHP vinkla/hashids |
| [laravel-captcha](https://crates.io/crates/laravel-captcha) | reCAPTCHA, Cloudflare Turnstile and hCaptcha |
| [laravel-geoip](https://crates.io/crates/laravel-geoip) | IP geolocation with MaxMind, ipinfo and ip-api |
| [laravel-breadcrumbs](https://crates.io/crates/laravel-breadcrumbs) | Breadcrumbs with HTML and JSON-LD output |
| [laravel-slug](https://crates.io/crates/laravel-slug) | URL slugs for models, Turkish-aware |

## License

MIT. See [LICENSE](LICENSE).
