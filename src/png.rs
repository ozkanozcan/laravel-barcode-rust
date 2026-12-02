use crate::barcode::RenderOptions;
use crate::encode::Encoded;
use crate::error::{Error, Result};

pub(crate) fn render(encoded: &Encoded, options: &RenderOptions) -> Result<Vec<u8>> {
    let (width, height) = options.dimensions(encoded.modules().len(), 0)?;
    let (columns, rows) = (width as usize, height as usize);
    let module = options.module_width as usize;
    let background = options.background;
    let foreground = options.foreground;

    // One row is built once and repeated for every bar row.
    let mut row = [background.r, background.g, background.b, background.a].repeat(columns);

    for (index, dark) in encoded.modules().iter().enumerate() {
        if !dark {
            continue;
        }

        let left = (options.quiet_zone as usize + index) * module;

        for column in left..left + module {
            row[column * 4..column * 4 + 4].copy_from_slice(&[foreground.r, foreground.g, foreground.b, foreground.a]);
        }
    }

    let pixels = row.repeat(rows);
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);

    let to_error = |error: png::EncodingError| Error::Png(error.to_string());
    let mut writer = encoder.write_header().map_err(to_error)?;
    writer.write_image_data(&pixels).map_err(to_error)?;
    writer.finish().map_err(to_error)?;

    Ok(out)
}
