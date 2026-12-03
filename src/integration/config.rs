use ::laravel::config::Section;

use crate::barcode::Barcode;
use crate::options::{Color, EccLevel, Symbology};

/// The `barcode` configuration section, read from the environment.
///
/// Override single fields in `src/app.rs` with `config.section_mut::<BarcodeConfig>().height = 80`.
#[derive(Debug, Clone, Section)]
pub struct BarcodeConfig {
    /// Default barcode type: `C128`, `C39`, `EAN13`, `UPCA`, `I25`, `CODABAR`, `QRCODE` and the
    /// others listed in [`Symbology`].
    #[env("BARCODE_TYPE", default = Symbology::Code128)]
    pub symbology: Symbology,
    /// Width of the narrowest bar in pixels.
    #[env("BARCODE_WIDTH", default = 2)]
    pub module_width: u32,
    /// Bar height in pixels.
    #[env("BARCODE_HEIGHT", default = 60)]
    pub height: u32,
    /// Quiet zone on each side of one-dimensional codes, in modules.
    #[env("BARCODE_MARGIN", default = 10)]
    pub quiet_zone: u32,
    /// Border around two-dimensional codes, in modules. Unset uses 4 for QR codes, 2 for PDF417
    /// and 1 for Data Matrix.
    #[env("BARCODE_MARGIN_2D")]
    pub matrix_quiet_zone: Option<u32>,
    /// Height of one module of a two-dimensional code in pixels. Unset uses `BARCODE_WIDTH`.
    #[env("BARCODE_MODULE_HEIGHT")]
    pub module_height: Option<u32>,
    /// QR code error correction level: `L`, `M`, `Q` or `H`.
    #[env("BARCODE_ECC", default = EccLevel::M)]
    pub ecc_level: EccLevel,
    /// Bar color, `#rrggbb`.
    #[env("BARCODE_FOREGROUND", default = Color::BLACK)]
    pub foreground: Color,
    /// Background color, `#rrggbb`, or `#ffffff00` for transparent.
    #[env("BARCODE_BACKGROUND", default = Color::WHITE)]
    pub background: Color,
    /// Print the code below the bars in SVG output.
    #[env("BARCODE_SHOW_TEXT", default = true)]
    pub show_text: bool,
}

impl BarcodeConfig {
    /// A [`Barcode`] builder with this section's defaults applied.
    #[must_use]
    pub fn builder(&self) -> Barcode {
        let mut barcode = Barcode::new(self.symbology)
            .module_width(self.module_width)
            .height(self.height)
            .quiet_zone(self.quiet_zone)
            .ecc_level(self.ecc_level)
            .foreground(self.foreground)
            .background(self.background)
            .show_text(self.show_text);

        if let Some(modules) = self.matrix_quiet_zone {
            barcode = barcode.matrix_quiet_zone(modules);
        }

        if let Some(pixels) = self.module_height {
            barcode = barcode.module_height(pixels);
        }

        barcode
    }
}
