use ::laravel::view::minijinja::value::Kwargs;
use ::laravel::view::minijinja::{Environment, Error as ViewError, ErrorKind, Value};

use crate::barcode::Barcode;
use crate::error::Error;
use crate::options::{Color, Symbology};

/// Adds `barcode(data, ..)` (inline SVG) and `barcode_uri(data, ..)` (SVG `data:` URI) to a view
/// environment. Both take the keyword arguments `type`, `width`, `height`, `margin`, `color`,
/// `background` and `text`, which override the configured defaults:
///
/// ```text
/// {{ barcode(sku, type="C128", height=50) }}
/// <img src="{{ barcode_uri(ean, type="EAN13", text=false) }}" alt="EAN">
/// ```
pub(crate) fn install(environment: &mut Environment<'static>, defaults: &Barcode) {
    let inline = defaults.clone();
    environment.add_function("barcode", move |data: String, kwargs: Kwargs| {
        let barcode = configure(&inline, &kwargs)?;

        barcode.svg_inline(&data).map(Value::from_safe_string).map_err(failed)
    });

    let uri = defaults.clone();
    environment.add_function("barcode_uri", move |data: String, kwargs: Kwargs| {
        let barcode = configure(&uri, &kwargs)?;

        barcode.svg_data_uri(&data).map(Value::from_safe_string).map_err(failed)
    });
}

fn configure(defaults: &Barcode, kwargs: &Kwargs) -> Result<Barcode, ViewError> {
    let mut barcode = defaults.clone();

    if let Some(symbology) = kwargs.get::<Option<String>>("type")? {
        barcode = barcode.symbology(symbology.parse::<Symbology>().map_err(failed)?);
    }

    if let Some(width) = kwargs.get::<Option<u32>>("width")? {
        barcode = barcode.module_width(width);
    }

    if let Some(height) = kwargs.get::<Option<u32>>("height")? {
        barcode = barcode.height(height);
    }

    if let Some(margin) = kwargs.get::<Option<u32>>("margin")? {
        barcode = barcode.quiet_zone(margin);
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

    kwargs.assert_all_used()?;

    Ok(barcode)
}

fn failed(error: Error) -> ViewError {
    ViewError::new(ErrorKind::InvalidOperation, error.to_string())
}
