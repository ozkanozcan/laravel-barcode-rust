use ::laravel::config::Section;

use crate::barcode::Barcode;
use crate::options::{Color, Symbology};

/// The `barcode` configuration section, read from the environment.
///
/// Override single fields in `src/app.rs` with `config.section_mut::<BarcodeConfig>().height = 80`.
#[derive(Debug, Clone, Section)]
pub struct BarcodeConfig {
    /// Default barcode type: `C128`, `C39`, `EAN13`, `UPCA`, `I25`, `CODABAR` and the others
    /// listed in [`Symbology`].
    #[env("BARCODE_TYPE", default = Symbology::Code128)]
    pub symbology: Symbology,
    /// Width of the narrowest bar in pixels.
    #[env("BARCODE_WIDTH", default = 2)]
    pub module_width: u32,
    /// Bar height in pixels.
    #[env("BARCODE_HEIGHT", default = 60)]
    pub height: u32,
    /// Quiet zone on each side, in modules.
    #[env("BARCODE_MARGIN", default = 10)]
    pub quiet_zone: u32,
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
        Barcode::new(self.symbology)
            .module_width(self.module_width)
            .height(self.height)
            .quiet_zone(self.quiet_zone)
            .foreground(self.foreground)
            .background(self.background)
            .show_text(self.show_text)
    }
}
