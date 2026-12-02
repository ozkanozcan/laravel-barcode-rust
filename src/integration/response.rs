use ::laravel::http::{IntoResponse, Response};

use crate::barcode::Barcode;
use crate::error::Result;

impl Barcode {
    /// Renders an SVG and wraps it in an `image/svg+xml` response, for a handler to return.
    ///
    /// ```ignore
    /// async fn label(factory: Inject<BarcodeFactory>) -> laravel::Result<Response> {
    ///     Ok(factory.make_for(Symbology::Ean13).svg_response("4006381333931")?)
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// The errors of [`Barcode::svg`].
    pub fn svg_response(&self, data: impl AsRef<str>) -> Result<Response> {
        Ok(self.svg(data)?.with_header("content-type", "image/svg+xml"))
    }

    /// Renders a PNG and wraps it in an `image/png` response.
    ///
    /// # Errors
    ///
    /// The errors of [`Barcode::png`].
    #[cfg(feature = "png")]
    pub fn png_response(&self, data: impl AsRef<str>) -> Result<Response> {
        Ok(self.png(data)?.with_header("content-type", "image/png"))
    }
}
