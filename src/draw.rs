//! Turns an [`Encoded`] pattern into positioned rectangles that SVG, PNG and HTML output share.

use std::collections::HashMap;

use crate::barcode::RenderOptions;
use crate::encode::{Encoded, Shape, Span};
use crate::error::{Error, Result};

/// Height reserved below one-dimensional bars for the human readable text.
pub(crate) const TEXT_HEIGHT: u32 = 16;
/// Font size of that text.
pub(crate) const FONT_SIZE: u32 = 12;

/// The largest image, in pixels, that rendering accepts.
const MAX_PIXELS: u64 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Rect {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Drawing {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rects: Vec<Rect>,
    /// The text below the bars and the y position of its baseline.
    pub(crate) label: Option<(String, u32)>,
}

pub(crate) fn layout(encoded: &Encoded, options: &RenderOptions, with_text: bool) -> Result<Drawing> {
    let quiet = u64::from(options.quiet_zone);
    let module_width = u64::from(options.module_width);
    let columns = encoded.columns() as u64;

    let (module_height, rows, label) = match encoded.shape() {
        Shape::Matrix { .. } => (u64::from(options.module_height), encoded.rows() as u64, false),
        _ => (
            u64::from(options.height),
            1,
            with_text && options.show_text && !encoded.text().is_empty() && matches!(encoded.shape(), Shape::Linear),
        ),
    };
    let quiet_rows = if encoded.is_matrix() { quiet } else { 0 };
    let bars_height = (rows + quiet_rows * 2) * module_height;
    let height = bars_height + if label { u64::from(TEXT_HEIGHT) } else { 0 };
    let width = (columns + quiet * 2) * module_width;

    let too_large = || Error::TooLarge { width, height };
    let (Ok(width32), Ok(height32)) = (u32::try_from(width), u32::try_from(height)) else {
        return Err(too_large());
    };

    if width * height > MAX_PIXELS {
        return Err(too_large());
    }

    let to_u32 = |value: u64| u32::try_from(value).map_err(|_| too_large());
    let mut rects: Vec<Rect> = Vec::new();

    match encoded.shape() {
        Shape::Matrix { columns } => {
            let mut open: HashMap<(usize, usize), (usize, usize)> = HashMap::new();

            for (row, modules) in encoded.modules().chunks(*columns).enumerate() {
                let mut x = 0;

                while x < modules.len() {
                    if !modules[x] {
                        x += 1;
                        continue;
                    }

                    let start = x;

                    while x < modules.len() && modules[x] {
                        x += 1;
                    }

                    match open.get_mut(&(start, x - start)) {
                        Some((index, last)) if *last + 1 == row => {
                            rects[*index].height += options.module_height;
                            *last = row;
                        }
                        _ => {
                            rects.push(Rect {
                                x: to_u32((quiet + start as u64) * module_width)?,
                                y: to_u32((quiet + row as u64) * module_height)?,
                                width: to_u32((x - start) as u64 * module_width)?,
                                height: options.module_height,
                            });
                            open.insert((start, x - start), (rects.len() - 1, row));
                        }
                    }
                }
            }
        }
        Shape::Linear => {
            let modules = encoded.modules();
            let mut x = 0;

            while x < modules.len() {
                if !modules[x] {
                    x += 1;
                    continue;
                }

                let start = x;

                while x < modules.len() && modules[x] {
                    x += 1;
                }

                rects.push(Rect {
                    x: to_u32((quiet + start as u64) * module_width)?,
                    y: 0,
                    width: to_u32((x - start) as u64 * module_width)?,
                    height: options.height,
                });
            }
        }
        Shape::Bars(spans) => {
            for (index, present) in encoded.modules().iter().enumerate() {
                if !present {
                    continue;
                }

                let Span { top, bottom } = spans[index];
                let top = u64::from(options.height) * u64::from(top) / 12;
                let bottom = u64::from(options.height) * u64::from(bottom) / 12;

                rects.push(Rect {
                    x: to_u32((quiet + index as u64) * module_width)?,
                    y: to_u32(top)?,
                    width: options.module_width,
                    height: to_u32(bottom.saturating_sub(top).max(1))?,
                });
            }
        }
    }

    Ok(Drawing {
        width: width32,
        height: height32,
        rects,
        label: label.then(|| (encoded.text().to_owned(), options.height + TEXT_HEIGHT - 4)),
    })
}
