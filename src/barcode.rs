use crate::base64;
use crate::encode::{self, Encoded};
use crate::error::Result;
use crate::options::{Color, EccLevel, Symbology};

/// The fluent barcode builder, the counterpart of `DNS1D` and `DNS2D` in the PHP package
/// `milon/barcode`.
///
/// For two-dimensional codes (QR code, PDF417, Data Matrix) [`module_width`](Self::module_width)
/// and [`module_height`](Self::module_height) size one module, like `$w` and `$h` of `DNS2D`.
///
/// ```
/// use laravel_barcode::{Barcode, Color, Symbology};
///
/// let svg = Barcode::new(Symbology::Ean13)
///     .module_width(2)
///     .height(80)
///     .foreground(Color::from_hex("#111827").unwrap())
///     .svg("4006381333931")
///     .unwrap();
///
/// assert!(svg.contains("4006381333931"));
/// ```
#[derive(Debug, Clone)]
pub struct Barcode {
    symbology: Symbology,
    module_width: u32,
    height: u32,
    quiet_zone: u32,
    module_height: Option<u32>,
    matrix_quiet_zone: Option<u32>,
    ecc: EccLevel,
    foreground: Color,
    background: Color,
    show_text: bool,
}

impl Default for Barcode {
    fn default() -> Self {
        Self::new(Symbology::default())
    }
}

impl Barcode {
    /// A builder for one symbology with the default options: 2 pixel modules, 60 pixel bars, a
    /// 10 module quiet zone, black on white, human readable text in SVG.
    #[must_use]
    pub const fn new(symbology: Symbology) -> Self {
        Self {
            symbology,
            module_width: 2,
            height: 60,
            quiet_zone: 10,
            module_height: None,
            matrix_quiet_zone: None,
            ecc: EccLevel::M,
            foreground: Color::BLACK,
            background: Color::WHITE,
            show_text: true,
        }
    }

    /// The symbology.
    #[must_use]
    pub const fn symbology(mut self, symbology: Symbology) -> Self {
        self.symbology = symbology;
        self
    }

    /// The width of the narrowest bar in pixels (the `$w` argument of `milon/barcode`). At least 1.
    #[must_use]
    pub const fn module_width(mut self, pixels: u32) -> Self {
        self.module_width = if pixels == 0 { 1 } else { pixels };
        self
    }

    /// The height of the bars in pixels (the `$h` argument). At least 1.
    #[must_use]
    pub const fn height(mut self, pixels: u32) -> Self {
        self.height = if pixels == 0 { 1 } else { pixels };
        self
    }

    /// The empty space left and right of the bars of one-dimensional codes, in modules. Scanners
    /// need about 10. See [`matrix_quiet_zone`](Self::matrix_quiet_zone) for two-dimensional codes.
    #[must_use]
    pub const fn quiet_zone(mut self, modules: u32) -> Self {
        self.quiet_zone = modules;
        self
    }

    /// The empty border around two-dimensional codes, in modules. The default is 4 for QR codes,
    /// 2 for PDF417 and 1 for Data Matrix.
    #[must_use]
    pub const fn matrix_quiet_zone(mut self, modules: u32) -> Self {
        self.matrix_quiet_zone = Some(modules);
        self
    }

    /// The height of one module of a two-dimensional code in pixels (the `$h` argument of
    /// `DNS2D`). Defaults to the module width, which gives square modules. At least 1.
    #[must_use]
    pub const fn module_height(mut self, pixels: u32) -> Self {
        self.module_height = Some(if pixels == 0 { 1 } else { pixels });
        self
    }

    /// The error correction level of QR codes. The default is [`EccLevel::M`].
    #[must_use]
    pub const fn ecc_level(mut self, level: EccLevel) -> Self {
        self.ecc = level;
        self
    }

    /// The bar color (the `$color` argument).
    #[must_use]
    pub const fn foreground(mut self, color: Color) -> Self {
        self.foreground = color;
        self
    }

    /// The background color. [`Color::TRANSPARENT`] leaves it out.
    #[must_use]
    pub const fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Whether SVG output prints the code below the bars (the `$showCode` argument). PNG output
    /// never prints text, because the crate carries no font.
    #[must_use]
    pub const fn show_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Validates and encodes `data` without rendering it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidCharacter`](crate::Error::InvalidCharacter),
    /// [`Error::InvalidLength`](crate::Error::InvalidLength) and
    /// [`Error::Checksum`](crate::Error::Checksum) for data the symbology rejects, and
    /// [`Error::FeatureDisabled`](crate::Error::FeatureDisabled) for a two-dimensional code whose
    /// cargo feature is off.
    pub fn encode(&self, data: impl AsRef<str>) -> Result<Encoded> {
        encode::encode(self.symbology, data.as_ref(), self.ecc)
    }

    /// Renders an SVG document (`getBarcodeSVG()`).
    ///
    /// # Errors
    ///
    /// The errors of [`encode`](Self::encode) and [`Error::TooLarge`](crate::Error::TooLarge).
    pub fn svg(&self, data: impl AsRef<str>) -> Result<String> {
        let encoded = self.encode(data)?;

        crate::svg::render(&encoded, &self.render_options(), true)
    }

    /// Renders the `<svg>` element without the XML prolog, to inline in HTML.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg).
    pub fn svg_inline(&self, data: impl AsRef<str>) -> Result<String> {
        let encoded = self.encode(data)?;

        crate::svg::render(&encoded, &self.render_options(), false)
    }

    /// An SVG as a `data:image/svg+xml;base64,...` URI, ready for an `<img src>`.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg).
    pub fn svg_data_uri(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(format!(
            "data:image/svg+xml;base64,{}",
            base64::encode(self.svg(data)?.as_bytes())
        ))
    }

    /// Renders the code as nested `div` elements (`getBarcodeHTML()`): a positioned container with
    /// one `div` per bar run. It needs no image, so it works where SVG does not, such as in email.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg).
    pub fn html(&self, data: impl AsRef<str>) -> Result<String> {
        let encoded = self.encode(data)?;

        crate::html::render(&encoded, &self.render_options())
    }

    /// Renders a PNG image (`getBarcodePNG()`), without text.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg) and [`Error::Png`](crate::Error::Png).
    #[cfg(feature = "png")]
    pub fn png(&self, data: impl AsRef<str>) -> Result<Vec<u8>> {
        let encoded = self.encode(data)?;

        crate::png::render(&encoded, &self.render_options())
    }

    /// A PNG as base64 text without the `data:` prefix, exactly what `getBarcodePNG()` returns in
    /// PHP.
    ///
    /// # Errors
    ///
    /// The errors of [`png`](Self::png).
    #[cfg(feature = "png")]
    pub fn png_base64(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(base64::encode(&self.png(data)?))
    }

    /// A PNG as a `data:image/png;base64,...` URI.
    ///
    /// # Errors
    ///
    /// The errors of [`png`](Self::png).
    #[cfg(feature = "png")]
    pub fn png_data_uri(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(format!("data:image/png;base64,{}", self.png_base64(data)?))
    }

    /// Writes a PNG file (`getBarcodePNGPath()`) and returns the path it wrote.
    ///
    /// # Errors
    ///
    /// The errors of [`png`](Self::png), and [`Error::Io`](crate::Error::Io) when the file cannot
    /// be written.
    #[cfg(feature = "png")]
    pub fn write_png(&self, data: impl AsRef<str>, path: impl AsRef<std::path::Path>) -> Result<std::path::PathBuf> {
        let bytes = self.png(data)?;

        std::fs::write(path.as_ref(), bytes).map_err(|error| crate::Error::Io(error.to_string()))?;

        Ok(path.as_ref().to_path_buf())
    }

    /// Writes an SVG file and returns the path it wrote.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg), and [`Error::Io`](crate::Error::Io) when the file cannot
    /// be written.
    pub fn write_svg(&self, data: impl AsRef<str>, path: impl AsRef<std::path::Path>) -> Result<std::path::PathBuf> {
        let svg = self.svg(data)?;

        std::fs::write(path.as_ref(), svg).map_err(|error| crate::Error::Io(error.to_string()))?;

        Ok(path.as_ref().to_path_buf())
    }

    fn render_options(&self) -> RenderOptions {
        let quiet_zone = if self.symbology.is_matrix() {
            self.matrix_quiet_zone.unwrap_or(match self.symbology {
                Symbology::QrCode => 4,
                Symbology::Pdf417 => 2,
                _ => 1,
            })
        } else {
            self.quiet_zone
        };

        RenderOptions {
            module_width: self.module_width,
            height: self.height,
            module_height: self.module_height.unwrap_or(self.module_width),
            quiet_zone,
            foreground: self.foreground,
            background: self.background,
            show_text: self.show_text,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RenderOptions {
    pub(crate) module_width: u32,
    pub(crate) height: u32,
    pub(crate) module_height: u32,
    pub(crate) quiet_zone: u32,
    pub(crate) foreground: Color,
    pub(crate) background: Color,
    pub(crate) show_text: bool,
}
