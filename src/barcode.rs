use crate::base64;
use crate::encode::{self, Encoded};
use crate::error::Result;
use crate::options::{Color, Symbology};

/// The fluent barcode builder, the counterpart of `DNS1D` in the PHP package `milon/barcode`.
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

    /// The empty space left and right of the bars, in modules. Scanners need about 10.
    #[must_use]
    pub const fn quiet_zone(mut self, modules: u32) -> Self {
        self.quiet_zone = modules;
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
    /// [`Error::Checksum`](crate::Error::Checksum) for data the symbology rejects.
    pub fn encode(&self, data: impl AsRef<str>) -> Result<Encoded> {
        encode::encode(self.symbology, data.as_ref())
    }

    /// Renders an SVG document (`getBarcodeSVG()`).
    ///
    /// # Errors
    ///
    /// The errors of [`encode`](Self::encode) and [`Error::TooLarge`](crate::Error::TooLarge).
    pub fn svg(&self, data: impl AsRef<str>) -> Result<String> {
        crate::svg::render(&self.encode(data)?, &self.render_options(), true)
    }

    /// Renders the `<svg>` element without the XML prolog, to inline in HTML.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg).
    pub fn svg_inline(&self, data: impl AsRef<str>) -> Result<String> {
        crate::svg::render(&self.encode(data)?, &self.render_options(), false)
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

    /// Renders a PNG image (`getBarcodePNG()`), without text.
    ///
    /// # Errors
    ///
    /// The errors of [`svg`](Self::svg) and [`Error::Png`](crate::Error::Png).
    #[cfg(feature = "png")]
    pub fn png(&self, data: impl AsRef<str>) -> Result<Vec<u8>> {
        crate::png::render(&self.encode(data)?, &self.render_options())
    }

    /// A PNG as a `data:image/png;base64,...` URI.
    ///
    /// # Errors
    ///
    /// The errors of [`png`](Self::png).
    #[cfg(feature = "png")]
    pub fn png_data_uri(&self, data: impl AsRef<str>) -> Result<String> {
        Ok(format!("data:image/png;base64,{}", base64::encode(&self.png(data)?)))
    }

    const fn render_options(&self) -> RenderOptions {
        RenderOptions {
            module_width: self.module_width,
            height: self.height,
            quiet_zone: self.quiet_zone,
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
    pub(crate) quiet_zone: u32,
    pub(crate) foreground: Color,
    pub(crate) background: Color,
    pub(crate) show_text: bool,
}

/// The largest image, in pixels, that rendering accepts.
const MAX_PIXELS: u64 = 100_000_000;

impl RenderOptions {
    /// The image width and height in pixels for a pattern of `modules` modules, plus `extra` pixels
    /// of height below the bars.
    pub(crate) fn dimensions(&self, modules: usize, extra: u32) -> Result<(u32, u32)> {
        let width = (modules as u64 + u64::from(self.quiet_zone) * 2) * u64::from(self.module_width);
        let height = u64::from(self.height) + u64::from(extra);

        match (u32::try_from(width), u32::try_from(height)) {
            (Ok(w), Ok(h)) if u64::from(w) * u64::from(h) <= MAX_PIXELS => Ok((w, h)),
            _ => Err(crate::Error::TooLarge { width, height }),
        }
    }
}
