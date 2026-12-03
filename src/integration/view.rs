use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::barcode::Barcode;
use crate::error::Error;
use crate::options::{Color, EccLevel, Symbology};

/// What a view function returns.
#[derive(Clone, Copy)]
enum Output {
    /// The inline `<svg>` element.
    Svg,
    /// An SVG `data:` URI.
    SvgUri,
    /// The `div` based HTML.
    Html,
    /// A PNG `data:` URI.
    #[cfg(feature = "png")]
    PngUri,
}

/// Adds the barcode functions to a view environment. All of them take the data and the keyword
/// arguments `type`, `width`, `height`, `module_height`, `margin`, `color`, `background`, `text`
/// and `ecc`, which override the configured defaults:
///
/// ```text
/// {{ barcode(sku, type="C128", height=50) }}
/// <img src="{{ barcode_uri(ean, type="EAN13", text=false) }}" alt="EAN">
/// {{ qrcode(url, width=4, ecc="Q") }}
/// <img src="{{ qrcode_uri(url) }}" alt="QR">
/// {{ barcode_html(sku) }}
/// <img src="{{ barcode_png(sku) }}" alt="barcode">
/// ```
///
/// `qrcode`, `datamatrix` and `pdf417` (and their `_uri` forms) fix the type. `margin` is the
/// quiet zone, in modules, of whichever kind of code is drawn.
pub(crate) fn install(environment: &mut Environment<'static>, defaults: &Barcode) {
    let functions: &[(&str, Option<Symbology>, Output)] = &[
        ("barcode", None, Output::Svg),
        ("barcode_uri", None, Output::SvgUri),
        ("barcode_html", None, Output::Html),
        #[cfg(feature = "png")]
        ("barcode_png", None, Output::PngUri),
        ("qrcode", Some(Symbology::QrCode), Output::Svg),
        ("qrcode_uri", Some(Symbology::QrCode), Output::SvgUri),
        ("datamatrix", Some(Symbology::DataMatrix), Output::Svg),
        ("datamatrix_uri", Some(Symbology::DataMatrix), Output::SvgUri),
        ("pdf417", Some(Symbology::Pdf417), Output::Svg),
        ("pdf417_uri", Some(Symbology::Pdf417), Output::SvgUri),
    ];

    for (name, fixed, output) in functions {
        let (defaults, fixed, output) = (defaults.clone(), *fixed, *output);

        environment.add_function(*name, move |data: String, kwargs: Kwargs| {
            let mut barcode = defaults.clone();

            if let Some(symbology) = fixed {
                barcode = barcode.symbology(symbology);
            }

            let barcode = configure(barcode, fixed.is_some(), &kwargs)?;
            let rendered = match output {
                Output::Svg => barcode.svg_inline(&data),
                Output::SvgUri => barcode.svg_data_uri(&data),
                Output::Html => barcode.html(&data),
                #[cfg(feature = "png")]
                Output::PngUri => barcode.png_data_uri(&data),
            };

            rendered.map(Value::from_safe_string).map_err(failed)
        });
    }
}

fn configure(mut barcode: Barcode, type_is_fixed: bool, kwargs: &Kwargs) -> Result<Barcode, ViewError> {
    if let Some(symbology) = kwargs.get::<Option<String>>("type")? {
        if type_is_fixed {
            return Err(ViewError::new(
                ErrorKind::InvalidOperation,
                "this function has a fixed barcode type, use barcode(..) to pick one",
            ));
        }

        barcode = barcode.symbology(symbology.parse::<Symbology>().map_err(failed)?);
    }

    if let Some(width) = kwargs.get::<Option<u32>>("width")? {
        barcode = barcode.module_width(width);
    }

    if let Some(height) = kwargs.get::<Option<u32>>("height")? {
        barcode = barcode.height(height);
    }

    if let Some(height) = kwargs.get::<Option<u32>>("module_height")? {
        barcode = barcode.module_height(height);
    }

    if let Some(margin) = kwargs.get::<Option<u32>>("margin")? {
        // The same argument sizes the quiet zone of both kinds; the builder uses the one that fits.
        barcode = barcode.quiet_zone(margin).matrix_quiet_zone(margin);
    }

    if let Some(color) = kwargs.get::<Option<String>>("color")? {
        barcode = barcode.foreground(color.parse::<Color>().map_err(failed)?);
    }

    if let Some(color) = kwargs.get::<Option<String>>("background")? {
        barcode = barcode.background(color.parse::<Color>().map_err(failed)?);
    }

    if let Some(show) = kwargs.get::<Option<bool>>("text")? {
        barcode = barcode.show_text(show);
    }

    if let Some(level) = kwargs.get::<Option<String>>("ecc")? {
        barcode = barcode.ecc_level(level.parse::<EccLevel>().map_err(failed)?);
    }

    kwargs.assert_all_used()?;

    Ok(barcode)
}

fn failed(error: Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}
