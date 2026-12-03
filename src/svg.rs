use std::fmt::Write as _;

use crate::barcode::RenderOptions;
use crate::draw::{self, FONT_SIZE};
use crate::encode::Encoded;
use crate::error::Result;
use crate::options::Color;

pub(crate) fn render(encoded: &Encoded, options: &RenderOptions, prolog: bool) -> Result<String> {
    let drawing = draw::layout(encoded, options, true)?;
    let (width, height) = (drawing.width, drawing.height);
    let mut svg = String::new();

    if prolog {
        svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }

    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\" shape-rendering=\"crispEdges\">"
    );

    if !options.background.is_transparent() {
        let _ = write!(
            svg,
            "<rect width=\"{width}\" height=\"{height}\"{}/>",
            fill(options.background)
        );
    }

    let _ = write!(svg, "<path{} d=\"", fill(options.foreground));

    for rect in &drawing.rects {
        let _ = write!(
            svg,
            "M{},{}h{}v{}h-{}z",
            rect.x, rect.y, rect.width, rect.height, rect.width
        );
    }

    svg.push_str("\"/>");

    if let Some((text, baseline)) = &drawing.label {
        let _ = write!(
            svg,
            "<text x=\"{}\" y=\"{baseline}\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"{FONT_SIZE}\"{}>{}</text>",
            f64::from(width) / 2.0,
            fill(options.foreground),
            escape(text)
        );
    }

    svg.push_str("</svg>");

    if prolog {
        svg.push('\n');
    }

    Ok(svg)
}

fn fill(color: Color) -> String {
    if color.is_opaque() {
        format!(" fill=\"{}\"", color.rgb_hex())
    } else {
        format!(
            " fill=\"{}\" fill-opacity=\"{}\"",
            color.rgb_hex(),
            (f64::from(color.a) / 255.0 * 1000.0).round() / 1000.0
        )
    }
}

pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());

    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(character),
        }
    }

    out
}
