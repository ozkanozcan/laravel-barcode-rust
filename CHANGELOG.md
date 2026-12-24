# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.2.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.2.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.2.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.2.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.2.0] - 2026-12-02

Covers the feature set of `milon/barcode`: every type of `DNS1D` and `DNS2D`.

### Added

- 2D codes: `QRCODE` (error correction `L`, `M`, `Q`, `H` through `Barcode::ecc_level`), `PDF417` and `DATAMATRIX`,
  behind the new default features `qrcode` (`qrcode` crate), `pdf417` and `datamatrix` (`rxing` crate). Modules are
  sized with `module_width` and the new `module_height`, the border with `matrix_quiet_zone`.
- 1D and postal types: `C39E`, `C39E+`, `S25+`, `EAN2`, `EAN5`, `UPCE`, `MSI`, `MSI+`, `CODE11`, `PHARMA`, `PHARMA2T`,
  `POSTNET`, `PLANET`, `RMS4CC`, `KIX`, `IMB` (Intelligent Mail) and `GS1-128`.
- HTML output (`Barcode::html`, `div` based like `getBarcodeHTML()`), `png_base64`, `write_png` and `write_svg`.
- `Encoded::columns`, `rows` and `is_matrix`, `Symbology::is_matrix`, `EccLevel`, `Error::FeatureDisabled` and `Error::Io`.
- Laravel: `BARCODE_MARGIN_2D`, `BARCODE_MODULE_HEIGHT` and `BARCODE_ECC`, `Barcode::html_response`, and the view
  functions `qrcode`, `qrcode_uri`, `datamatrix`, `datamatrix_uri`, `pdf417`, `pdf417_uri`, `barcode_html` and
  `barcode_png` (plus the keyword arguments `module_height` and `ecc` on every function).
- `NOTICE` file crediting `milon/barcode` and the third-party crates.

### Changed

- `Symbology` has new variants and `Symbology::ALL` lists them all. Code that matches on `Symbology` exhaustively needs
  new arms. `Encoded::modules` of a 2D code is the grid row by row.
- `BarcodeConfig` has the new fields `matrix_quiet_zone`, `module_height` and `ecc_level`.
- `quiet_zone` now documents that it applies to 1D codes only.

## [0.1.2] - 2026-12-02

### Added

- `Symbology::ALL`, a const slice of every symbology, like `Kind::ALL` in laravel-national-ids.

## [0.1.1] - 2026-12-02

### Changed

- README states that this is a community package, not an official Laravel package, and links to the full list of OzSuite packages.

## [0.1.0] - 2026-12-02

First release, a Rust counterpart of the PHP package `milon/barcode` (1D barcodes).

### Added

- `Barcode` fluent builder: symbology, module width, bar height, quiet zone, bar and background color (with alpha)
  and human readable text.
- Symbologies: Code 128 (automatic character sets, plus forced A, B and C), Code 39 (with optional modulo 43
  check character), Code 93, EAN-13, EAN-8, UPC-A, Interleaved 2 of 5 (with optional check digit), Standard 2 of 5
  and Codabar. Names follow `milon/barcode` (`C128`, `EAN13`, `I25`, ...).
- SVG output (document, inline element and `data:` URI) and PNG output (bytes and `data:` URI, `png` feature).
- Check digits are computed from short input and verified on full input.
- Typed `Error` with `InvalidCharacter` (with position), `InvalidLength`, `Checksum` (expected and actual digit),
  `TooLarge` and option errors.
- `laravel` feature (default): `BarcodeConfig` section with `BARCODE_*` variables, `BarcodeServiceProvider`,
  `BarcodeFactory` singleton and `svg_response` / `png_response` helpers.
- `minijinja` feature (default): `barcode(..)` and `barcode_uri(..)` view functions.
