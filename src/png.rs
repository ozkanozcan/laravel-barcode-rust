use crate::barcode::RenderOptions;
use crate::draw;
use crate::encode::Encoded;
use crate::error::{Error, Result};

pub(crate) fn render(encoded: &Encoded, options: &RenderOptions) -> Result<Vec<u8>> {
    let drawing = draw::layout(encoded, options, false)?;
    let (width, height) = (drawing.width, drawing.height);
    let columns = width as usize;
    let background = options.background;
    let foreground = [
        options.foreground.r,
        options.foreground.g,
        options.foreground.b,
        options.foreground.a,
    ];

    let mut pixels = [background.r, background.g, background.b, background.a].repeat(columns * height as usize);

    for rect in &drawing.rects {
        for row in rect.y as usize..(rect.y + rect.height) as usize {
            for column in rect.x as usize..(rect.x + rect.width) as usize {
                let at = (row * columns + column) * 4;

                pixels[at..at + 4].copy_from_slice(&foreground);
            }
        }
    }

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
