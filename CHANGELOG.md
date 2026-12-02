# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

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
